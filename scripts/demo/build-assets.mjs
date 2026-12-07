#!/usr/bin/env node
/**
 * 把 record-demo.sh 录制的原始 MP4 转为 README 可用的 GIF / MP4，
 * 并幂等地把引用写入 README.md 与 README.zh-CN.md。
 *
 * 用法: node scripts/demo/build-assets.mjs <rawDir> <assetDir> [rootDir]
 */

import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const [rawDir, assetDirInput, rootInput] = process.argv.slice(2)
if (!rawDir || !assetDirInput) {
  console.error('用法: node build-assets.mjs <rawDir> <assetDir> [rootDir]')
  process.exit(1)
}

const root = resolve(rootInput ?? process.cwd())
const assetDir = resolve(root, assetDirInput)
const ffmpeg = process.env.FFMPEG ?? '/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg'

if (!existsSync(ffmpeg)) {
  console.error(`ffmpeg 不存在: ${ffmpeg}`)
  process.exit(1)
}
mkdirSync(assetDir, { recursive: true })

const VARIANTS = [
  { suffix: 'en', locale: 'en-US', gifAlt: 'ENote demo: notes, todos and profile switching', mp4Label: 'Watch the MP4' },
  { suffix: 'zh-CN', locale: 'zh-CN', gifAlt: 'ENote 演示：笔记、待办与 Profile 切换', mp4Label: '观看 MP4' },
]

function run(args) {
  execFileSync(ffmpeg, args, { stdio: ['ignore', 'ignore', 'inherit'] })
}

function sizeKb(path) {
  return Math.round(statSync(path).size / 1024)
}

for (const variant of VARIANTS) {
  const raw = join(rawDir, `demo-${variant.suffix}.mov`)
  if (!existsSync(raw)) {
    console.warn(`⚠ 跳过 ${variant.suffix}: 未找到 ${raw}`)
    continue
  }

  const mp4 = join(assetDir, `enote-demo-${variant.suffix}.mp4`)
  const gif = join(assetDir, `enote-demo-${variant.suffix}.gif`)

  console.log(`==> [${variant.suffix}] 生成 MP4`)
  run([
    '-y', '-i', raw,
    '-vf', 'scale=1280:-2:flags=lanczos',
    '-an', '-c:v', 'libx264', '-crf', '28', '-preset', 'medium',
    '-pix_fmt', 'yuv420p', '-movflags', '+faststart',
    mp4,
  ])

  console.log(`==> [${variant.suffix}] 生成 GIF（调色板优化）`)
  run([
    '-y', '-i', raw,
    '-filter_complex',
    '[0:v] fps=12,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle',
    '-loop', '0', gif,
  ])

  console.log(`    ${variant.suffix}: GIF ${sizeKb(gif)} KB / MP4 ${sizeKb(mp4)} KB`)
}

// ---- README 注入（幂等） ----
const START = '<!-- demo-assets:start -->'
const END = '<!-- demo-assets:end -->'

const targets = [
  {
    file: join(root, 'README.md'),
    block: (v) => {
      const en = VARIANTS.find((x) => x.suffix === 'en')
      return `${START}\n![${en.gifAlt}](doc/assets/enote-demo-en.gif)\n\n> [${en.mp4Label}](doc/assets/enote-demo-en.mp4) · [中文文档](README.zh-CN.md)\n${END}`
    },
  },
  {
    file: join(root, 'README.zh-CN.md'),
    block: () => {
      const zh = VARIANTS.find((x) => x.suffix === 'zh-CN')
      return `${START}\n![${zh.gifAlt}](doc/assets/enote-demo-zh-CN.gif)\n\n> [${zh.mp4Label}](doc/assets/enote-demo-zh-CN.mp4) · [English](README.md)\n${END}`
    },
  },
]

for (const target of targets) {
  if (!existsSync(target.file)) {
    console.warn(`⚠ 跳过: 未找到 ${target.file}`)
    continue
  }
  let text = readFileSync(target.file, 'utf8')
  const block = target.block()

  if (text.includes(START) && text.includes(END)) {
    const before = text.indexOf(START)
    const after = text.indexOf(END) + END.length
    text = text.slice(0, before) + block + text.slice(after)
  } else {
    // 插入到 H1 之后、语言链接之前
    const lines = text.split('\n')
    const h1Index = lines.findIndex((line) => line.startsWith('# '))
    const insertAt = h1Index >= 0 ? h1Index + 1 : 0
    lines.splice(insertAt, 0, '', block)
    text = lines.join('\n')
  }

  writeFileSync(target.file, text)
  console.log(`==> 已更新 ${target.file}`)
}
