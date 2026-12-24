#!/usr/bin/env python3
"""ENote MCP Server L1 全量回归测试。

通过 stdio JSON-RPC 直接驱动 `enote-mcp`，覆盖：
  - 协议握手与 19 个工具清单
  - MCP 总开关 / 工具级开关 / 升级兼容自动启用
  - 笔记本、标签、笔记、待办清单、待办的完整 CRUD
  - 搜索过滤、分页、统计与参数边界
  - 三层访问控制（笔记自身 / 标签 / 笔记本；待办自身 / 标签 / 清单 / 关联笔记）
  - 加密笔记强制拒绝 AI 访问

隔离保证：使用临时 HOME / XDG_DATA_HOME / APPDATA 构造独立 profile 与 SQLite 文件，
不读写用户真实 ENote 数据。可在 CI 中无 GUI、无 TCC 授权运行。

用法：
  python3 scripts/test/mcp_regression.py
  python3 scripts/test/mcp_regression.py --bin /path/to/enote-mcp --verbose
  python3 scripts/test/mcp_regression.py --json report.json --keep-temp
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import re
import selectors
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

EXPECTED_TOOLS = [
    "search_notes",
    "get_note",
    "create_note",
    "update_note",
    "delete_note",
    "list_notebooks",
    "create_notebook",
    "list_tags",
    "create_tag",
    "note_stats",
    "search_todos",
    "get_todo",
    "create_todo",
    "update_todo",
    "complete_todo",
    "delete_todo",
    "list_todo_lists",
    "create_todo_list",
    "todo_stats",
]

ENCRYPTED_PREFIX = "ENOTE_ENC_V2:"
PROFILE_ID = "mcp-regression"
RUN_TOKEN = "ENOTE_REGRESSION_7F3A9C"


class IsolatedEnv:
    """临时 HOME 下的独立 ENote profile 与 SQLite 数据库。"""

    def __init__(self) -> None:
        self.root = Path(tempfile.mkdtemp(prefix="enote-mcp-regression-"))
        self.env = os.environ.copy()
        self.env["HOME"] = str(self.root)
        self.env["XDG_DATA_HOME"] = str(self.root / ".local" / "share")
        self.env["APPDATA"] = str(self.root)
        for var in ("ENOTE_MCP_BIN", "RUST_LOG"):
            self.env.pop(var, None)

        system = platform.system()
        if system == "Windows":
            self.app_dir = self.root / "net.easycloudcn.enote"
        elif system == "Darwin":
            self.app_dir = (
                self.root / "Library" / "Application Support" / "net.easycloudcn.enote"
            )
        else:
            self.app_dir = Path(self.env["XDG_DATA_HOME"]) / "net.easycloudcn.enote"
        (self.app_dir / "profiles").mkdir(parents=True, exist_ok=True)
        (self.app_dir / "settings").mkdir(parents=True, exist_ok=True)
        self.db_path = self.root / "regression.db"

        self._write_index(PROFILE_ID)
        self._write_profile()
        self.set_settings({"mcpEnabled": "1"})

    def _write_index(self, active: str) -> None:
        (self.app_dir / "profiles.yml").write_text(
            f"active: {active}\nautoConnect: true\n", encoding="utf-8"
        )

    def _write_profile(self) -> None:
        (self.app_dir / "profiles" / f"{PROFILE_ID}.yml").write_text(
            "name: MCP Regression\n"
            "datasource:\n"
            "  type: sqlite\n"
            f'  path: "{self.db_path}"\n'
            "security:\n"
            "  content-encryption: false\n",
            encoding="utf-8",
        )

    def set_settings(self, values: dict[str, str]) -> None:
        (self.app_dir / "settings" / f"{PROFILE_ID}.yml").write_text(
            "".join(f'{k}: "{v}"\n' for k, v in values.items()), encoding="utf-8"
        )

    def db(self) -> sqlite3.Connection:
        return sqlite3.connect(str(self.db_path))

    def update_access(self, table: str, row_id: int, access: int) -> None:
        assert table in ("notebook", "tag", "note", "todo_list", "todo")
        try:
            with self.db() as con:
                cur = con.execute(
                    f"UPDATE {table} SET mcp_access = ? WHERE id = ?", (access, row_id)
                )
                assert cur.rowcount == 1, f"{table} id={row_id} 不存在"
        except sqlite3.Error as exc:
            raise RuntimeError(f"UPDATE {table}.mcp_access (id={row_id}, access={access}) 失败: {exc}") from exc

    def update_content(self, note_id: int, content: str) -> None:
        try:
            with self.db() as con:
                cur = con.execute("UPDATE note SET content = ? WHERE id = ?", (content, note_id))
                assert cur.rowcount == 1, f"note id={note_id} 不存在"
        except sqlite3.Error as exc:
            raise RuntimeError(f"UPDATE note.content (id={note_id}) 失败: {exc}") from exc

    def cleanup(self, keep: bool = False) -> None:
        if keep:
            print(f"[info] 保留临时目录: {self.root}", file=sys.stderr)
        else:
            shutil.rmtree(self.root, ignore_errors=True)


class McpSession:
    """enote-mcp stdio JSON-RPC 客户端。"""

    def __init__(self, binary: Path, env: IsolatedEnv, profile: str = PROFILE_ID) -> None:
        self.binary = binary
        self.env = env
        self.profile = profile
        self.proc: subprocess.Popen[str] | None = None
        self._stderr_file: Any = None
        self.stderr_path = env.root / f"enote-mcp-{id(self)}.stderr.log"
        self._seq = 0

    def stderr_text(self, tail: int = 0) -> str:
        if self._stderr_file is not None:
            self._stderr_file.flush()
        if not self.stderr_path.exists():
            return ""
        text = self.stderr_path.read_text(encoding="utf-8", errors="replace")
        return text[-tail:] if tail > 0 else text

    def start(self, expect_success: bool = True) -> tuple[str, str, int]:
        assert self.proc is None, "McpSession 已启动"
        # stderr 重定向到文件：enote-mcp 的 INFO 日志量很大，PIPE 不读取会写满并阻塞进程
        self._stderr_file = open(self.stderr_path, "w", encoding="utf-8")
        self.proc = subprocess.Popen(
            [str(self.binary), "--profile", self.profile],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self._stderr_file,
            text=True,
            encoding="utf-8",
            env=self.env.env,
        )
        self._seq = 0
        if not expect_success:
            try:
                self.proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
            code = self.proc.returncode or -1
            err = self.stderr_text()
            self.proc = None
            if self._stderr_file:
                self._stderr_file.close()
                self._stderr_file = None
            return "", err, code
        init = self.request(
            "initialize",
            {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "enote-regression", "version": "1.0"},
            },
        )
        if "error" in init:
            _, err = self.stop()
            raise AssertionError(f"initialize 失败: {init['error']}\nstderr: {err[-1000:]}")
        self.notify("notifications/initialized", {})
        return "", "", 0

    def stop(self) -> tuple[str, str]:
        if self.proc is None:
            return "", ""
        proc = self.proc
        self.proc = None
        try:
            if proc.stdin:
                proc.stdin.close()
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
        if proc.stdout:
            proc.stdout.close()
        err = self.stderr_text()
        if self._stderr_file:
            self._stderr_file.close()
            self._stderr_file = None
        return "", err

    def request(self, method: str, params: dict[str, Any], timeout: float = 15.0) -> dict[str, Any]:
        assert self.proc is not None and self.proc.stdin and self.proc.stdout
        self._seq += 1
        msg = {"jsonrpc": "2.0", "id": self._seq, "method": method, "params": params}
        self.proc.stdin.write(json.dumps(msg, ensure_ascii=False) + "\n")
        self.proc.stdin.flush()
        sel = selectors.DefaultSelector()
        sel.register(self.proc.stdout, selectors.EVENT_READ)
        try:
            ready = sel.select(timeout)
            line = self.proc.stdout.readline() if ready else ""
        finally:
            sel.close()
        if not line:
            _, err = self.stop()
            raise RuntimeError(
                f"MCP 无响应或进程退出（{method}，超时 {timeout}s），stderr: {err.strip()[-1000:]}"
            )
        return json.loads(line)

    def notify(self, method: str, params: dict[str, Any]) -> None:
        assert self.proc is not None and self.proc.stdin
        self.proc.stdin.write(
            json.dumps({"jsonrpc": "2.0", "method": method, "params": params}) + "\n"
        )
        self.proc.stdin.flush()

    def list_tools(self) -> dict[str, Any]:
        return self.request("tools/list", {})

    def call(self, name: str, arguments: dict[str, Any] | None = None) -> dict[str, Any]:
        return self.request("tools/call", {"name": name, "arguments": arguments or {}})


def result_of(resp: dict[str, Any], *, allow_error: bool = False) -> dict[str, Any]:
    if not allow_error and "error" in resp:
        raise AssertionError(f"JSON-RPC 错误: {resp['error']}")
    return resp.get("result", {})


def text_of(resp: dict[str, Any]) -> str:
    res = result_of(resp, allow_error=True)
    blocks = res.get("content", [])
    assert blocks, f"空 content: {resp}"
    return "".join(str(b.get("text", "")) for b in blocks if b.get("type") == "text")


def payload(resp: dict[str, Any]) -> Any:
    """解析工具返回的 JSON 文本；非 JSON 时返回纯文本。"""
    raw = text_of(resp)
    try:
        return json.loads(raw)
    except json.JSONDecodeError:
        return raw


def expect_ok(resp: dict[str, Any], context: str = "") -> Any:
    assert "error" not in resp, f"{context}: 不应报错，实际 {resp['error']}"
    res = resp["result"]
    assert not res.get("isError"), f"{context}: 返回 isError=true: {res}"
    return payload(resp)


def expect_denied(resp: dict[str, Any], context: str, must_contain: str | None = None) -> str:
    if "error" in resp:
        msg = json.dumps(resp["error"], ensure_ascii=False)
    elif resp.get("result", {}).get("isError"):
        msg = text_of(resp)
    else:
        raise AssertionError(f"{context}: 期望拒绝，实际成功: {resp}")
    if must_contain:
        assert must_contain in msg, f"{context}: 期望包含「{must_contain}」，实际: {msg}"
    return msg


def parse_id(text: str) -> int:
    match = re.search(r"ID:\s*(\d+)", text)
    assert match, f"无法从响应解析 ID: {text}"
    return int(match.group(1))


class Runner:
    def __init__(self, verbose: bool = False, fail_fast: bool = False) -> None:
        self.verbose = verbose
        self.fail_fast = fail_fast
        self.results: list[dict[str, str]] = []

    def case(self, name: str, fn) -> None:
        try:
            fn()
        except Exception as exc:  # noqa: BLE001 - 测试收集器需要捕获全部失败
            self.results.append({"name": name, "status": "FAIL", "detail": str(exc)})
            print(f"FAIL  {name}\n      {exc}", file=sys.stderr, flush=True)
            if self.fail_fast:
                raise
        else:
            self.results.append({"name": name, "status": "PASS", "detail": ""})
            if self.verbose:
                print(f"PASS  {name}", flush=True)

    def group(self, title: str) -> None:
        if self.verbose:
            print(f"\n--- {title} ---", flush=True)

    def summary(self) -> dict[str, Any]:
        passed = sum(1 for r in self.results if r["status"] == "PASS")
        failed = len(self.results) - passed
        return {
            "total": len(self.results),
            "passed": passed,
            "failed": failed,
            "cases": self.results,
        }


def is_disabled_error(resp: dict[str, Any], tool: str) -> bool:
    msg = json.dumps(resp.get("error", {}), ensure_ascii=False)
    if "error" not in resp:
        msg += text_of(resp)
    return f"Tool '{tool}' is disabled" in msg


def run_suite(
    binary: Path,
    runner: Runner,
    keep_temp: bool = False,
) -> dict[str, Any]:
    env = IsolatedEnv()
    session = McpSession(binary, env)
    ids: dict[str, int] = {}

    try:
        # ------------------------------------------------------------------
        # A. 协议握手与工具清单
        # ------------------------------------------------------------------
        runner.group("A. 协议握手与工具清单")
        session.start()
        info = session.request(
            "initialize",
            {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "enote-regression", "version": "1.0"},
            },
        )["result"]

        def case_init():
            si = info["serverInfo"]
            assert si["name"] == "enote-mcp", si
            assert re.fullmatch(r"\d+\.\d+\.\d+", si["version"]), si
            assert info["capabilities"].get("tools") is not None, info

        runner.case("A01 initialize 返回 serverInfo 与 tools capability", case_init)

        tools_resp = session.list_tools()
        tools = result_of(tools_resp)["tools"]
        tool_names = [t["name"] for t in tools]

        def case_tools():
            assert set(tool_names) == set(EXPECTED_TOOLS), (
                f"缺失: {set(EXPECTED_TOOLS) - set(tool_names)}, "
                f"多余: {set(tool_names) - set(EXPECTED_TOOLS)}"
            )
            for t in tools:
                assert t.get("description"), f"{t['name']} 缺少 description"
                assert isinstance(t.get("inputSchema"), dict), f"{t['name']} 缺少 inputSchema"

        runner.case("A02 tools/list 返回 19 个工具及完整 schema", case_tools)

        # ------------------------------------------------------------------
        # B. 工具级开关与升级兼容
        # ------------------------------------------------------------------
        runner.group("B. MCP 总开关与工具级开关")
        session.stop()

        def case_disabled_master():
            env.set_settings({"mcpEnabled": "0"})
            s = McpSession(binary, env)
            _, err, _ = s.start(expect_success=False)
            assert "MCP 未启用" in err, err
            # 恢复默认启用
            env.set_settings({"mcpEnabled": "1"})

        runner.case("B01 总开关关闭时启动失败并提示启用", case_disabled_master)

        def case_tool_filter():
            env.set_settings(
                {
                    "mcpEnabled": "1",
                    "mcpEnabledTools": "list_notebooks,list_tags",
                    "mcpKnownTools": ",".join(EXPECTED_TOOLS),
                }
            )
            s = McpSession(binary, env)
            s.start()
            try:
                names = [t["name"] for t in result_of(s.list_tools())["tools"]]
                assert set(names) == {"list_notebooks", "list_tags"}, names
                resp = s.call("create_tag", {"name": "should-fail"})
                assert is_disabled_error(resp, "create_tag"), resp
                assert isinstance(expect_ok(s.call("list_notebooks")), list)
            finally:
                s.stop()
            env.set_settings({"mcpEnabled": "1"})

        runner.case("B02 mcpEnabledTools 限制清单并拒绝未启用工具", case_tool_filter)

        def case_known_tools_upgrade():
            # 未配置 mcpKnownTools → 认定为旧版升级，新增工具自动启用
            env.set_settings({"mcpEnabled": "1", "mcpEnabledTools": "list_notebooks"})
            s = McpSession(binary, env)
            s.start()
            try:
                names = [t["name"] for t in result_of(s.list_tools())["tools"]]
                assert len(names) == len(EXPECTED_TOOLS), names
            finally:
                s.stop()
            env.set_settings({"mcpEnabled": "1"})

        runner.case("B03 缺少 mcpKnownTools 时自动启用新增工具", case_known_tools_upgrade)

        session.start()

        # ------------------------------------------------------------------
        # C. 笔记本与标签
        # ------------------------------------------------------------------
        runner.group("C. 笔记本与标签")

        def case_create_notebook():
            msg = text_of(session.call("create_notebook", {"name": f"NB-{RUN_TOKEN}", "description": "回归笔记本"}))
            ids["nb"] = parse_id(msg)
            assert "回归笔记本" in msg or "NB-" in msg, msg

        runner.case("C01 create_notebook 创建笔记本", case_create_notebook)

        def case_list_notebooks():
            items = expect_ok(session.call("list_notebooks"), "list_notebooks")
            found = [n for n in items if n["id"] == ids["nb"]]
            assert len(found) == 1, items
            assert found[0]["name"] == f"NB-{RUN_TOKEN}", found[0]
            assert found[0]["mcpAccess"] == 0, found[0]

        runner.case("C02 list_notebooks 包含新建笔记本且 mcpAccess 正确", case_list_notebooks)

        def case_create_tag():
            msg = text_of(session.call("create_tag", {"name": f"TAG-{RUN_TOKEN}"}))
            ids["tag"] = parse_id(msg)

        runner.case("C03 create_tag 创建标签", case_create_tag)

        def case_list_tags():
            items = expect_ok(session.call("list_tags"), "list_tags")
            found = [t for t in items if t["id"] == ids["tag"]]
            assert len(found) == 1, items
            assert found[0]["name"] == f"TAG-{RUN_TOKEN}", found[0]
            assert found[0]["mcpAccess"] == 0, found[0]

        runner.case("C04 list_tags 包含新建标签且 mcpAccess 正确", case_list_tags)

        # ------------------------------------------------------------------
        # D. 笔记 CRUD、搜索、统计
        # ------------------------------------------------------------------
        runner.group("D. 笔记 CRUD、搜索与统计")

        def case_create_note():
            msg = text_of(
                session.call(
                    "create_note",
                    {
                        "title": f"NOTE-A-{RUN_TOKEN}",
                        "content": "<p>alpha content for regression</p>",
                        "notebook_id": ids["nb"],
                        "tag_ids": [ids["tag"]],
                    },
                )
            )
            ids["note_a"] = parse_id(msg)

        runner.case("D01 create_note 创建带笔记本与标签的笔记", case_create_note)

        def case_get_note():
            detail = expect_ok(session.call("get_note", {"note_id": ids["note_a"]}), "get_note")
            assert detail["id"] == ids["note_a"], detail
            assert detail["title"] == f"NOTE-A-{RUN_TOKEN}", detail
            assert "alpha content" in detail["content"], detail
            assert detail["notebookId"] == ids["nb"], detail
            assert any(t["id"] == ids["tag"] for t in detail["tags"]), detail

        runner.case("D02 get_note 返回完整详情与关联信息", case_get_note)

        def case_create_note_b():
            msg = text_of(
                session.call(
                    "create_note",
                    {
                        "title": f"NOTE-B-{RUN_TOKEN}",
                        "content": "<p>beta content for pagination</p>",
                    },
                )
            )
            ids["note_b"] = parse_id(msg)

        runner.case("D03 create_note 创建第二条笔记（分页用途）", case_create_note_b)

        def case_search_notes_keyword():
            res = expect_ok(session.call("search_notes", {"keyword": "alpha content"}), "search_notes")
            assert res["total"] >= 1, res
            assert any(n["id"] == ids["note_a"] for n in res["notes"]), res
            assert all("alpha content" in n["snippet"] for n in res["notes"]), res
            empty = expect_ok(session.call("search_notes", {"keyword": "NO_SUCH_KEYWORD_XYZ"}), "empty search")
            assert empty["total"] == 0 and empty["notes"] == [], empty

        runner.case("D04 search_notes 关键词命中与空结果", case_search_notes_keyword)

        def case_search_notes_filters():
            by_nb = expect_ok(session.call("search_notes", {"notebook_id": ids["nb"]}), "by notebook")
            assert any(n["id"] == ids["note_a"] for n in by_nb["notes"]), by_nb
            assert all(n["id"] != ids["note_b"] for n in by_nb["notes"]), by_nb
            by_tag = expect_ok(session.call("search_notes", {"tag_id": ids["tag"]}), "by tag")
            assert any(n["id"] == ids["note_a"] for n in by_tag["notes"]), by_tag

        runner.case("D05 search_notes 按笔记本与标签过滤", case_search_notes_filters)

        def case_search_notes_paging():
            p1 = expect_ok(session.call("search_notes", {"page": 1, "page_size": 1}), "page 1")
            assert len(p1["notes"]) == 1, p1
            assert p1["total"] >= 2 and p1["totalPages"] >= 2, p1
            p2 = expect_ok(session.call("search_notes", {"page": 2, "page_size": 1}), "page 2")
            assert len(p2["notes"]) == 1, p2
            assert p2["notes"][0]["id"] != p1["notes"][0]["id"], (p1, p2)
            capped = expect_ok(session.call("search_notes", {"page_size": 999}), "page size cap")
            assert len(capped["notes"]) <= 50, capped

        runner.case("D06 search_notes 分页与每页上限", case_search_notes_paging)

        def case_note_stats():
            stats = expect_ok(session.call("note_stats"), "note_stats")
            assert stats["total"] >= 2, stats
            assert str(ids["nb"]) in stats["notebookCounts"], stats
            assert stats["notebookCounts"][str(ids["nb"])] >= 1, stats

        runner.case("D07 note_stats 总数与分笔记本统计", case_note_stats)

        def case_update_note():
            msg = text_of(
                session.call(
                    "update_note",
                    {
                        "note_id": ids["note_a"],
                        "title": f"NOTE-A-UPDATED-{RUN_TOKEN}",
                        "content": "<p>updated alpha content</p>",
                        "tag_ids": [],
                    },
                )
            )
            assert "更新成功" in msg, msg
            detail = expect_ok(session.call("get_note", {"note_id": ids["note_a"]}), "get after update")
            assert detail["title"] == f"NOTE-A-UPDATED-{RUN_TOKEN}", detail
            assert "updated alpha content" in detail["content"], detail
            assert detail["tags"] == [], detail

        runner.case("D08 update_note 更新字段并清空标签", case_update_note)

        def case_delete_note():
            msg = text_of(session.call("delete_note", {"note_id": ids["note_b"]}))
            assert "回收站" in msg, msg
            res = expect_ok(session.call("search_notes", {"keyword": "beta content"}), "search after delete")
            assert all(n["id"] != ids["note_b"] for n in res["notes"]), res

        runner.case("D09 delete_note 移入回收站后从搜索中隐藏", case_delete_note)

        # ------------------------------------------------------------------
        # E. 待办清单与待办 CRUD、搜索、统计
        # ------------------------------------------------------------------
        runner.group("E. 待办清单与待办 CRUD、搜索与统计")

        def case_create_todo_list():
            msg = text_of(
                session.call(
                    "create_todo_list",
                    {"name": f"TL-{RUN_TOKEN}", "icon": "check", "color": "#3366ff"},
                )
            )
            ids["todo_list"] = parse_id(msg)

        runner.case("E01 create_todo_list 创建待办清单", case_create_todo_list)

        def case_list_todo_lists():
            items = expect_ok(session.call("list_todo_lists"), "list_todo_lists")
            found = [i for i in items if i["id"] == ids["todo_list"]]
            assert len(found) == 1, items
            assert found[0]["name"] == f"TL-{RUN_TOKEN}", found[0]

        runner.case("E02 list_todo_lists 包含新建清单", case_list_todo_lists)

        def case_create_todo():
            msg = text_of(
                session.call(
                    "create_todo",
                    {
                        "title": f"TODO-A-{RUN_TOKEN}",
                        "description": "regression todo details",
                        "priority": 3,
                        "due_date": "2030-01-02 12:00:00",
                        "list_id": ids["todo_list"],
                        "tag_ids": [ids["tag"]],
                        "note_id": ids["note_a"],
                    },
                )
            )
            ids["todo_a"] = parse_id(msg)

        runner.case("E03 create_todo 创建带清单/标签/关联笔记的待办", case_create_todo)

        def case_get_todo():
            todo = expect_ok(session.call("get_todo", {"todo_id": ids["todo_a"]}), "get_todo")
            assert todo["id"] == ids["todo_a"], todo
            assert todo["title"] == f"TODO-A-{RUN_TOKEN}", todo
            assert todo["description"] == "regression todo details", todo
            assert todo["priority"] == 3, todo
            assert todo["listId"] == ids["todo_list"], todo
            assert todo["noteId"] == ids["note_a"], todo

        runner.case("E04 get_todo 返回完整待办字段", case_get_todo)

        def case_update_todo():
            msg = text_of(
                session.call(
                    "update_todo",
                    {
                        "todo_id": ids["todo_a"],
                        "title": f"TODO-A-UPDATED-{RUN_TOKEN}",
                        "description": "updated details",
                        "priority": 1,
                        "due_date": "2030-02-03 08:30:00",
                        "tag_ids": [],
                    },
                )
            )
            assert "更新成功" in msg, msg
            todo = expect_ok(session.call("get_todo", {"todo_id": ids["todo_a"]}), "get after update")
            assert todo["title"] == f"TODO-A-UPDATED-{RUN_TOKEN}", todo
            assert todo["description"] == "updated details", todo
            assert todo["priority"] == 1, todo
            assert "2030-02-03" in str(todo.get("dueDate")), todo

        runner.case("E05 update_todo 更新标题/备注/优先级/截止日期与标签", case_update_todo)

        def case_complete_todo():
            first = text_of(session.call("complete_todo", {"todo_id": ids["todo_a"]}))
            assert "已完成" in first and "未完成" not in first, first
            stats = expect_ok(session.call("todo_stats"), "todo_stats after complete")
            assert stats["completedCount"] >= 1, stats
            second = text_of(session.call("complete_todo", {"todo_id": ids["todo_a"]}))
            assert "未完成" in second, second

        runner.case("E06 complete_todo 切换完成状态并反映到统计", case_complete_todo)

        def case_create_todo_b():
            msg = text_of(
                session.call(
                    "create_todo",
                    {"title": f"TODO-B-{RUN_TOKEN}", "due_date": "not-a-date"},
                )
            )
            ids["todo_b"] = parse_id(msg)
            todo = expect_ok(session.call("get_todo", {"todo_id": ids["todo_b"]}), "invalid due_date")
            assert todo["dueDate"] is None, todo

        runner.case("E07 create_todo 忽略非法截止日期格式", case_create_todo_b)

        def case_search_todos():
            by_kw = expect_ok(
                session.call("search_todos", {"keyword": "TODO-A-UPDATED"}), "search todos keyword"
            )
            assert any(t["id"] == ids["todo_a"] for t in by_kw), by_kw
            by_list = expect_ok(
                session.call("search_todos", {"list_id": ids["todo_list"]}), "search todos list"
            )
            assert any(t["id"] == ids["todo_a"] for t in by_list), by_list
            assert all(t["id"] != ids["todo_b"] for t in by_list), by_list
            pending = expect_ok(
                session.call("search_todos", {"completed": False, "view": "all"}), "pending todos"
            )
            assert any(t["id"] == ids["todo_a"] for t in pending), pending
            assert any(t["id"] == ids["todo_b"] for t in pending), pending
            text_of(session.call("complete_todo", {"todo_id": ids["todo_a"]}))
            done = expect_ok(
                session.call("search_todos", {"completed": True, "view": "all"}), "completed todos"
            )
            assert [t["id"] for t in done] == [ids["todo_a"]], done
            pending2 = expect_ok(
                session.call("search_todos", {"completed": False}), "pending todos after complete"
            )
            assert all(t["id"] != ids["todo_a"] for t in pending2), pending2
            text_of(session.call("complete_todo", {"todo_id": ids["todo_a"]}))
            capped = expect_ok(session.call("search_todos", {"page_size": 999}), "page size cap")
            assert isinstance(capped, list) and len(capped) <= 50, capped

        runner.case("E08 search_todos 关键词/清单/完成状态/视图/分页", case_search_todos)

        def case_todo_stats():
            stats = expect_ok(session.call("todo_stats"), "todo_stats")
            for key in ("totalCount", "completedCount", "pendingCount", "todayCount", "overdueCount", "completionRate"):
                assert key in stats, (key, stats)
            assert stats["totalCount"] >= 2, stats
            assert stats["pendingCount"] >= 1, stats

        runner.case("E09 todo_stats 返回全部统计字段", case_todo_stats)

        def case_delete_todo():
            msg = text_of(session.call("delete_todo", {"todo_id": ids["todo_b"]}))
            assert "回收站" in msg, msg
            res = expect_ok(session.call("search_todos", {"keyword": "TODO-B-"}), "after delete")
            assert all(t["id"] != ids["todo_b"] for t in res), res

        runner.case("E10 delete_todo 移入回收站后从搜索中隐藏", case_delete_todo)

        # ------------------------------------------------------------------
        # F. 三层访问控制矩阵（直接修改隔离 SQLite 的 mcp_access）
        # ------------------------------------------------------------------
        runner.group("F. 三层访问控制与加密笔记")

        def case_notebook_deny():
            env.update_access("notebook", ids["nb"], 3)
            try:
                res = expect_ok(session.call("search_notes", {"keyword": "updated alpha"}), "search nb deny")
                assert all(n["id"] != ids["note_a"] for n in res["notes"]), res
                expect_denied(session.call("get_note", {"note_id": ids["note_a"]}), "get nb deny", "denied")
                expect_denied(session.call("update_note", {"note_id": ids["note_a"], "title": "x"}), "update nb deny", "denied")
                expect_denied(session.call("delete_note", {"note_id": ids["note_a"]}), "delete nb deny", "denied")
                expect_denied(
                    session.call("create_note", {"title": "blocked", "notebook_id": ids["nb"]}),
                    "create into denied notebook",
                    "denied",
                )
            finally:
                env.update_access("notebook", ids["nb"], 0)

        runner.case("F01 笔记本 Deny 阻断读/写/创建并过滤搜索", case_notebook_deny)

        def case_notebook_readonly():
            env.update_access("notebook", ids["nb"], 2)
            try:
                detail = expect_ok(session.call("get_note", {"note_id": ids["note_a"]}), "get nb readonly")
                assert detail["id"] == ids["note_a"], detail
                expect_denied(session.call("update_note", {"note_id": ids["note_a"], "title": "x"}), "update nb readonly", "read-only")
                expect_denied(session.call("delete_note", {"note_id": ids["note_a"]}), "delete nb readonly", "read-only")
                expect_denied(
                    session.call("create_note", {"title": "blocked", "notebook_id": ids["nb"]}),
                    "create into readonly notebook",
                    "read-only",
                )
            finally:
                env.update_access("notebook", ids["nb"], 0)

        runner.case("F02 笔记本 ReadOnly 允许读但阻断写", case_notebook_readonly)

        def case_tag_deny_and_readonly():
            # D08 清空过标签，此处恢复关联以验证标签级权限
            text_of(
                session.call(
                    "update_note", {"note_id": ids["note_a"], "tag_ids": [ids["tag"]]}
                )
            )
            env.update_access("tag", ids["tag"], 3)
            try:
                res = expect_ok(session.call("search_notes", {"keyword": "updated alpha"}), "search tag deny")
                assert all(n["id"] != ids["note_a"] for n in res["notes"]), res
                expect_denied(session.call("get_note", {"note_id": ids["note_a"]}), "get tag deny", "denied")
            finally:
                env.update_access("tag", ids["tag"], 2)
            try:
                expect_ok(session.call("get_note", {"note_id": ids["note_a"]}), "get tag readonly")
                expect_denied(session.call("update_note", {"note_id": ids["note_a"], "title": "x"}), "update tag readonly", "read-only")
            finally:
                env.update_access("tag", ids["tag"], 0)

        runner.case("F03 标签 Deny/ReadOnly 作用于关联笔记", case_tag_deny_and_readonly)

        def case_note_self_override():
            # 笔记自身 ReadWrite 覆盖 Deny 笔记本
            env.update_access("notebook", ids["nb"], 3)
            env.update_access("note", ids["note_a"], 1)
            try:
                expect_ok(session.call("get_note", {"note_id": ids["note_a"]}), "note rw overrides nb deny")
                expect_ok(session.call("update_note", {"note_id": ids["note_a"], "title": f"NOTE-A-{RUN_TOKEN}"}), "note rw update")
            finally:
                env.update_access("notebook", ids["nb"], 0)
                env.update_access("note", ids["note_a"], 0)
            # 笔记自身 Deny 覆盖 ReadWrite 上层
            env.update_access("note", ids["note_a"], 3)
            try:
                expect_denied(session.call("get_note", {"note_id": ids["note_a"]}), "note self deny", "denied")
            finally:
                env.update_access("note", ids["note_a"], 0)

        runner.case("F04 笔记自身权限优先级高于笔记本与标签", case_note_self_override)

        def case_encrypted_note():
            env.update_access("notebook", ids["nb"], 1)
            env.update_access("tag", ids["tag"], 1)
            env.update_access("note", ids["note_a"], 1)
            env.update_content(ids["note_a"], ENCRYPTED_PREFIX + "YWJjZGVmZ2hpamtsbW5vcA==")
            try:
                res = expect_ok(session.call("search_notes", {"keyword": "NOTE-A-"}), "search encrypted")
                assert all(n["id"] != ids["note_a"] for n in res["notes"]), res
                expect_denied(session.call("get_note", {"note_id": ids["note_a"]}), "get encrypted", "denied")
                expect_denied(session.call("update_note", {"note_id": ids["note_a"], "title": "x"}), "update encrypted", "denied")
                expect_denied(session.call("delete_note", {"note_id": ids["note_a"]}), "delete encrypted", "denied")
            finally:
                env.update_content(ids["note_a"], "<p>updated alpha content</p>")
                env.update_access("note", ids["note_a"], 0)
                env.update_access("tag", ids["tag"], 0)
                env.update_access("notebook", ids["nb"], 0)

        runner.case("F05 加密笔记强制 Deny，即使自身与上层均为 ReadWrite", case_encrypted_note)

        def case_todo_list_deny():
            env.update_access("todo_list", ids["todo_list"], 3)
            try:
                res = expect_ok(session.call("search_todos", {"keyword": "TODO-A-UPDATED"}), "search todo list deny")
                assert all(t["id"] != ids["todo_a"] for t in res), res
                expect_denied(session.call("get_todo", {"todo_id": ids["todo_a"]}), "get todo list deny")
                expect_denied(session.call("update_todo", {"todo_id": ids["todo_a"], "title": "x"}), "update todo list deny")
                expect_denied(session.call("complete_todo", {"todo_id": ids["todo_a"]}), "complete todo list deny")
                expect_denied(session.call("delete_todo", {"todo_id": ids["todo_a"]}), "delete todo list deny")
                expect_denied(
                    session.call("create_todo", {"title": "blocked", "list_id": ids["todo_list"]}),
                    "create todo in denied list",
                )
            finally:
                env.update_access("todo_list", ids["todo_list"], 0)

        runner.case("F06 待办清单 Deny 阻断读写并过滤搜索", case_todo_list_deny)

        def case_todo_list_readonly_and_self():
            env.update_access("todo_list", ids["todo_list"], 2)
            try:
                expect_ok(session.call("get_todo", {"todo_id": ids["todo_a"]}), "get todo list readonly")
                expect_denied(session.call("update_todo", {"todo_id": ids["todo_a"], "title": "x"}), "update todo list readonly")
                # 待办自身 ReadWrite 覆盖清单 ReadOnly
                env.update_access("todo", ids["todo_a"], 1)
                expect_ok(session.call("update_todo", {"todo_id": ids["todo_a"], "title": f"TODO-A-{RUN_TOKEN}"}), "todo rw overrides list ro")
                env.update_access("todo", ids["todo_a"], 0)
                # 待办自身 Deny
                env.update_access("todo", ids["todo_a"], 3)
                expect_denied(session.call("get_todo", {"todo_id": ids["todo_a"]}), "todo self deny")
                env.update_access("todo", ids["todo_a"], 0)
            finally:
                env.update_access("todo", ids["todo_a"], 0)
                env.update_access("todo_list", ids["todo_list"], 0)

        runner.case("F07 待办清单 ReadOnly 与待办自身权限覆盖", case_todo_list_readonly_and_self)

        def case_linked_note_deny():
            # 关联笔记 Deny → 待办连带 Deny（安全优先，不可被待办自身 ReadWrite 覆盖）
            env.update_access("todo", ids["todo_a"], 1)
            env.update_access("note", ids["note_a"], 3)
            try:
                res = expect_ok(session.call("search_todos", {"keyword": "TODO-A-"}), "search todo linked deny")
                assert all(t["id"] != ids["todo_a"] for t in res), res
                expect_denied(session.call("get_todo", {"todo_id": ids["todo_a"]}), "get todo linked deny", "denied")
            finally:
                env.update_access("note", ids["note_a"], 0)
                env.update_access("todo", ids["todo_a"], 0)

        runner.case("F08 关联 Deny 笔记的待办连带禁止访问", case_linked_note_deny)

        # ------------------------------------------------------------------
        # G. 参数与错误边界
        # ------------------------------------------------------------------
        runner.group("G. 参数与错误边界")

        def case_missing_required():
            r1 = session.call("create_note", {})
            assert r1.get("result", {}).get("isError") and "missing field `title`" in text_of(r1), r1
            r2 = session.call("get_note", {})
            assert r2.get("result", {}).get("isError") and "missing field `note_id`" in text_of(r2), r2
            r3 = session.call("unknown_tool", {})
            assert "error" in r3 or r3.get("result", {}).get("isError"), r3

        runner.case("G01 缺少必填参数与未知工具返回错误", case_missing_required)

        def case_missing_ids():
            expect_denied(session.call("get_note", {"note_id": 99999999}), "missing note", "not found")
            expect_denied(
                session.call("update_note", {"note_id": 99999999, "title": "x"}),
                "missing note update",
                "not found",
            )
            expect_denied(session.call("get_todo", {"todo_id": 99999999}), "missing todo", "not found")

        runner.case("G02 不存在的笔记/待办 ID 返回友好错误", case_missing_ids)

        def case_encrypted_linked_note():
            # 加密笔记的关联待办同样应被拒绝（安全优先）
            env.update_content(ids["note_a"], ENCRYPTED_PREFIX + "AAAA")
            try:
                res = expect_ok(session.call("search_todos", {"keyword": "TODO-A-"}), "search todo linked encrypted")
                assert all(t["id"] != ids["todo_a"] for t in res), res
            finally:
                env.update_content(ids["note_a"], "<p>updated alpha content</p>")

        runner.case("G03 关联加密笔记的待办连带过滤", case_encrypted_linked_note)

        return runner.summary()
    finally:
        session.stop()
        env.cleanup(keep=keep_temp)


def find_binary(explicit: str | None) -> Path:
    if explicit:
        p = Path(explicit).expanduser().resolve()
        if not p.is_file():
            raise SystemExit(f"找不到 MCP 二进制: {p}")
        return p
    candidates = [
        Path(__file__).resolve().parents[2] / "target" / "release" / "enote-mcp",
        Path(__file__).resolve().parents[2] / "target" / "debug" / "enote-mcp",
    ]
    for p in candidates:
        if p.is_file():
            return p
    raise SystemExit(
        "找不到 enote-mcp，请先运行 `cargo build -p enote-mcp` 或用 --bin 指定路径"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="ENote MCP Server L1 全量回归测试")
    parser.add_argument("--bin", help="enote-mcp 可执行文件路径（默认自动探测 target/）")
    parser.add_argument("--verbose", "-v", action="store_true", help="打印每个用例结果")
    parser.add_argument("--fail-fast", action="store_true", help="首个失败即停止")
    parser.add_argument("--keep-temp", action="store_true", help="保留隔离测试目录")
    parser.add_argument("--json", dest="json_path", help="将结果写入 JSON 文件")
    args = parser.parse_args()

    binary = find_binary(args.bin)
    runner = Runner(verbose=args.verbose, fail_fast=args.fail_fast)
    print(f"ENote MCP 回归测试 | binary: {binary}")
    try:
        summary = run_suite(binary, runner, keep_temp=args.keep_temp)
    except Exception as exc:  # noqa: BLE001 - fail-fast 或环境异常
        print(f"FATAL  {exc}", file=sys.stderr)
        summary = runner.summary()
        summary["fatal"] = str(exc)

    if args.json_path:
        Path(args.json_path).write_text(
            json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )

    print(
        f"\n汇总: {summary['passed']}/{summary['total']} 通过"
        + (f", {summary['failed']} 失败" if summary["failed"] else "")
    )
    return 0 if summary["failed"] == 0 and "fatal" not in summary else 1


if __name__ == "__main__":
    sys.exit(main())
