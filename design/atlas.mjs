import fs from 'node:fs'
import vm from 'node:vm'

const read = file => fs.readFileSync(new URL(file, import.meta.url), 'utf8')
const { produce, produceFrame } = vm.runInNewContext(
  [read('sprite.js'), read('produce.js'), '({produce, produceFrame})'].join(';\n')
)
// Match the native role order even if the gallery is rearranged.
const themes = JSON.parse(read('../src/themes.json'))
const names = themes.map(t=>t.name)
const colors = themes.flatMap(t=>['ink','paper','soft','accent','label','light'].flatMap(key=>Array.from(Buffer.from(t[key].slice(1),'hex'))))
fs.writeFileSync(new URL('../native/src/colors.rgb',import.meta.url), Buffer.from(colors))
const pixels = 56 * 48
// 256 BGRA entries followed by one byte per pixel. Index 0 is transparent.
const atlas = Buffer.alloc(1024 + names.length * 36 * pixels)
const palette = new Map()
let next = 1024
for (const name of names) {
  const id = produce.findIndex(item => item.name === name)
  if (id < 0) throw new Error('Missing role ' + name)
  for (let mode = 0; mode < 6; mode++) {
    for (let frame = 0; frame < 6; frame++) {
      const rgba = produceFrame(id, mode, frame)
      if (rgba.length !== pixels * 4) throw new Error('Invalid sprite dimensions')
      for (let i = 0; i < rgba.length; i += 4) {
        if (rgba[i + 3]) {
          const color = (rgba[i] << 16) | (rgba[i+1] << 8) | rgba[i+2]
          if (!palette.has(color)) {
            if (palette.size >= 255) throw new Error('Palette overflow')
            const index = palette.size + 1
            palette.set(color, index)
            atlas.writeUInt32LE(color, index * 4)
          }
          atlas[next] = palette.get(color)
        }
        next++
      }
    }
  }
}
fs.writeFileSync(new URL('../native/src/buddy.idx',import.meta.url), atlas)
