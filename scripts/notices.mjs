import { copyFile, readFile, writeFile } from 'node:fs/promises'
const notices = await readFile('target/notices.txt', 'utf8')
await writeFile(
  'public/licenses/Rust.txt',
  notices
    .replace(/\r\n?/g, '\n')
    .replace(/[ \t]+$/gm, '')
    .trimEnd() + '\n'
)
await copyFile('LICENSE', 'public/licenses/Auenwacht.txt')
