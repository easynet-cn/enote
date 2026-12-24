## 20. MCP (AI Tool Integration)

### 20.1 Feature Overview

MCP (Model Context Protocol) is an open protocol proposed by Anthropic that allows AI assistants to interact with external tools and data sources. ENote includes a built-in MCP Server that enables AI clients such as Claude Desktop, Claude Code, and Cursor to directly read and write note data.

Through MCP integration, AI assistants can:

- Search and read note content to obtain knowledge context
- Create new notes based on conversations to automatically organize information
- Update existing notes to supplement or modify content
- Manage notebooks and tags to organize knowledge structures

All write operations performed through MCP are recorded in the note history and marked as "AI Tool" source, ensuring auditability and rollback capability.

### 20.2 Configuration and Activation

The MCP Server is a standalone binary launched on demand by the AI client over Standard Input/Output (STDIO); the ENote desktop window does not need to be running.

**Step 1: Enable the MCP Master Switch**

Turn on "Enable MCP" in ENote's settings panel (Section [14.8 MCP Settings](14-settings.md#148-mcp-settings)). The setting is stored per profile and takes effect immediately.

If you use the legacy `application.yml` single-database mode instead, enable MCP in that file:

```yaml
# MCP Server Configuration
mcp:
  enabled: true
```

**Step 2: Build MCP Server**

From the project root, run:

```bash
cargo build --release -p enote-mcp
```

After building, the `enote-mcp` executable is generated in the `target/release/` directory (you can also download the standalone artifact for your platform from GitHub Releases).

**Step 3: Configure AI Client**

Using Claude Desktop as an example, add the following to `claude_desktop_config.json` (Profile mode, recommended):

```json
{
  "mcpServers": {
    "enote": {
      "command": "/path/to/enote-mcp",
      "args": ["--profile", "local-notes"]
    }
  }
}
```

`--profile` selects the profile ID to connect to; when omitted, the profile marked active in `profiles.yml` is used. For the legacy `application.yml` single-database mode, use `["--config", "/path/to/application.yml"]` instead; `--profile` and `--config` are mutually exclusive.

The configuration for Claude Code is similar (`.claude/settings.json`); STDIO-capable clients such as Cherry Studio can use the same `command` and `args`.

**Step 4: Fine-Grained Control in Settings Panel**

Turn individual MCP tools on or off in ENote's settings panel as needed. Changes take effect immediately without restarting the MCP Server.

### 20.3 Available Tools

The MCP Server provides the following 19 tools, in two categories: notes and todos.

**Note tools (10)**

| Tool Name | Description | Type | Access Control |
|-----------|-------------|------|----------------|
| `search_notes` | Search notes with keyword, notebook, and tag filtering; returns paginated results | Read | Automatically filters "Deny" notes |
| `get_note` | Get the full content of a specified note (including HTML, tags, notebook info) | Read | Checks read permission |
| `create_note` | Create a new note; can specify title, content, notebook, and tags | Write | Checks write permission on target notebook |
| `update_note` | Update an existing note's title, content, notebook, or tags | Write | Checks write permission on the note |
| `delete_note` | Delete a note (moves to trash; can be restored in the app) | Write | Checks write permission on the note |
| `list_notebooks` | List all notebooks (includes AI access permission field) | Read | Metadata always visible |
| `create_notebook` | Create a new notebook | Write | -- |
| `list_tags` | List all tags (includes AI access permission field) | Read | Metadata always visible |
| `create_tag` | Create a new tag | Write | -- |
| `note_stats` | Get note statistics (total count and per-notebook counts) | Read | -- |

**Todo tools (9)**

| Tool Name | Description | Type | Access Control |
|-----------|-------------|------|----------------|
| `search_todos` | Search todos with keyword, list, tag, completion status, and view (today/planned/overdue) filtering; returns paginated results | Read | Automatically filters "Deny" todos |
| `get_todo` | Get details of a specified todo (including priority, due date, list, linked note) | Read | Checks read permission |
| `create_todo` | Create a todo; can specify priority, due date, list, tags, and linked note | Write | Checks write permission on target list |
| `update_todo` | Update an existing todo's title, notes, priority, due date, list, or tags | Write | Checks write permission on the todo |
| `complete_todo` | Toggle a todo's completion status (repeating todos roll over to the next cycle) | Write | Checks write permission on the todo |
| `delete_todo` | Delete a todo (moves to trash; can be restored in the app) | Write | Checks write permission on the todo |
| `list_todo_lists` | List all todo lists (includes AI access permission field) | Read | Metadata always visible |
| `create_todo_list` | Create a new todo list | Write | -- |
| `todo_stats` | Get todo statistics (total, completed, pending, due today, overdue, completion rate) | Read | -- |

> **Security Note:** Dangerous operations such as permanent deletion, emptying the trash, and encryption/decryption are not exposed through MCP, preventing AI tools from accidentally causing data loss.

### 20.4 Access Control

ENote's MCP access control uses a three-layer architecture, providing coarse-to-fine access control from global to data level.

#### 20.4.1 Three-Layer Access Control Architecture

```
AI Request -> (1) Global MCP Switch -> (2) Tool-Level Switch -> (3) Data-Level Access Control
              (Settings Panel)         (Settings Panel)         (mcp_access field)
```

| Layer | Scope | Configuration Location |
|-------|-------|----------------------|
| **Layer 1: Global Switch** | Controls whether MCP is enabled; all AI tools are unavailable when off | Settings -> MCP -> Enable MCP |
| **Layer 2: Tool-Level Switch** | Controls whether each MCP tool (e.g., search, create, update) is available | Settings -> MCP -> Individual tool switches |
| **Layer 3: Data-Level Access Control** | Controls AI read/write permissions for specific notebooks/tags/notes | Notebook/Tag edit dialog, Note settings dialog |

The three layers complement each other without conflict. Global and tool-level controls determine "whether you can use this tool", while data-level control determines "whether you can access this data".

Regarding tool-level control:

1. **`list_tools` Dynamic Filtering:** When an AI client calls `list_tools`, the MCP Server reads the list of enabled tools from the settings database and returns only enabled tools. Disabled tools are invisible to the AI.

2. **Secondary Verification on Call:** Before each tool invocation, the MCP Server checks again whether the tool is enabled to prevent bypassing.

Changes to MCP switches in the settings panel take effect immediately -- after a user disables a tool, the AI client will no longer see that tool the next time it calls `list_tools`.

#### 20.4.2 Data-Level Access Control (mcp_access)

Notebooks, tags, notes, as well as todos and todo lists, each have an "AI Access Permission" (`mcp_access`) field supporting four levels:

| Value | Name | Meaning |
|-------|------|---------|
| Inherit | Inherit | Inherit permission from the parent level (default value, backward compatible) |
| Read-Write | ReadWrite | AI can read and modify |
| Read-Only | ReadOnly | AI can only read, cannot modify or delete |
| Deny | Deny | AI cannot access at all; invisible in search results |

#### 20.4.3 Permission Resolution Rules

For a note, the effective permission is resolved by the following priority from highest to lowest:

1. **Encrypted Note -> Forced Deny:** Encrypted notes are always denied AI access and cannot be overridden.
2. **Note's Own Setting:** If the note's AI access permission is not "Inherit", the note's own setting is used. Note-level settings can **relax** or **tighten** upper-level restrictions.
3. **Tag Settings:** If the note is associated with multiple tags, the **most restrictive** permission among all non-"Inherit" tags is used.
4. **Notebook Settings:** If all of the above are "Inherit", the notebook's setting is used. If both tags and notebook have non-"Inherit" settings, the more restrictive of the two is used.
5. **Default Read-Write:** If all levels are "Inherit", read-write access is allowed by default (the global MCP switch already controls the overall entry point).

**Examples:**

| Notebook Setting | Tag Setting | Note Setting | Effective Permission | Explanation |
|-----------------|-------------|--------------|---------------------|-------------|
| Read-Write | Read-Only | Inherit | **Read-Only** | Inherits tag restriction |
| Deny | Read-Write | Inherit | **Deny** | Notebook denied, takes the more restrictive value |
| Deny | -- | Read-Write | **Read-Write** | Note explicitly overrides, relaxing the upper-level restriction |
| Read-Only | -- | Deny | **Deny** | Note explicitly overrides, tightening the upper-level restriction |
| Read-Write | -- | Read-Write (encrypted note) | **Deny** | Encrypted notes are always denied, cannot be overridden |

**Todo permission resolution rules:**

For a todo, the effective permission is resolved by the following priority from highest to lowest:

1. **Linked Note -> Cascading Deny:** If a todo links to a note (via "Linked Note") whose permission resolves to "Deny", the todo is **also denied**. This is a safety-first rule and **cannot** be overridden by the todo's own setting (to prevent a todo from revealing the existence of a denied note).
2. **Todo's Own Setting:** If the todo's AI access permission is not "Inherit", the todo's own setting is used (may relax or tighten upper-level restrictions).
3. **Tag Settings:** Among the todo's associated tags, the **most restrictive** permission among all non-"Inherit" tags is used (todos share the same tag system as notes).
4. **List Setting:** If all of the above are "Inherit", the todo list's setting is used. If both tags and the list have non-"Inherit" settings, the more restrictive of the two is used.
5. **Default Read-Write:** If all levels are "Inherit", read-write access is allowed by default.

**Examples:**

| Linked Note | List Setting | Tag Setting | Todo Setting | Effective Permission | Explanation |
|-------------|--------------|-------------|--------------|---------------------|-------------|
| Deny | Read-Write | Inherit | Read-Write | **Deny** | Linked note cascades deny, takes precedence over everything |
| Allowed | Read-Write | Read-Only | Inherit | **Read-Only** | Inherits tag restriction |
| None | Deny | Read-Write | Inherit | **Deny** | List and tag take the more restrictive value |
| None | Read-Write | None | Deny | **Deny** | Todo explicitly tightens |

> **Note:** Set a todo's permission in the todo edit dialog; set a list's permission when creating the list.

**Metadata Visibility Note:** `list_notebooks` and `list_tags` always return all entries (including the `mcpAccess` field). The AI can see notebook and tag names and permission markers but cannot access the content of denied notes.

**Access Control Behavior for Each MCP Tool:**

| Tool | Access Control Behavior |
|------|------------------------|
| `search_notes` | Search results automatically filter out "Deny" notes; "Read-Only" notes are returned normally |
| `get_note` | Checks read permission; "Deny" notes return a rejection message |
| `create_note` | Checks write permission on the target notebook; "Read-Only" or "Deny" notebooks do not allow creation |
| `update_note` | Checks write permission; "Read-Only" or "Deny" notes are rejected for updates |
| `delete_note` | Checks write permission; "Read-Only" or "Deny" notes are rejected for deletion |
| `list_notebooks` | Returns all notebooks (including `mcpAccess` field), no filtering |
| `list_tags` | Returns all tags (including `mcpAccess` field), no filtering |
| `note_stats` | Normal statistics (counts may include denied notes) |
| `search_todos` | Search results automatically filter out "Deny" todos; "Read-Only" todos are returned normally |
| `get_todo` | Checks read permission; "Deny" todos return a rejection message |
| `create_todo` | Checks write permission on the target list; "Read-Only" or "Deny" lists do not allow creation |
| `update_todo` | Checks write permission; "Read-Only" or "Deny" todos are rejected for updates |
| `complete_todo` | Checks write permission; "Read-Only" or "Deny" todos are rejected for toggling |
| `delete_todo` | Checks write permission; "Read-Only" or "Deny" todos are rejected for deletion |
| `list_todo_lists` | Returns all todo lists (including `mcpAccess` field), no filtering |
| `create_todo_list` | Creates a new list; not affected by todo data-level permissions |
| `todo_stats` | Normal statistics (counts may include denied todos) |

#### 20.4.4 Setting AI Access Permissions

**Notebook Level:**

1. Select the notebook in the sidebar and click Menu -> Edit.
2. Find the "AI Access Permission" dropdown at the bottom of the edit dialog.
3. Select the desired permission level and click Save.
4. All notes in this notebook that do not have individual permission settings will inherit this setting.

**Tag Level:**

1. Select the tag in the sidebar and click Menu -> Edit.
2. Find the "AI Access Permission" dropdown at the bottom of the edit dialog.
3. Select the desired permission level and click Save.
4. All notes with this tag that do not have individual permission settings will be affected by this setting.

**Note Level:**

1. In editing mode, click the "Settings" button (gear icon) in the toolbar.
2. Find the "AI Access Permission" dropdown at the bottom of the note settings dialog.
3. Select the desired permission level and click Save.
4. Note-level explicit settings override notebook and tag settings.

> **Tip:** In the sidebar, notebooks and tags with an AI access permission other than "Inherit" display a shield icon, making it easy to quickly identify which items have AI access control enabled.

### 20.5 Operation Source Tracking

The note history records include an "Operation Source" field that distinguishes the originator of the operation:

| Source | Description |
|--------|-------------|
| **User Operation** | Operations performed through the ENote interface |
| **AI Tool** | Operations initiated by an AI client through the MCP protocol |

In the history table, the operation source is displayed alongside the operation type (Create / Modify / Delete), making it easy for users to identify which modifications were made by AI, facilitating auditing and rollback.
