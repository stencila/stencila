import { constants } from 'zlib'
import { dirname, resolve } from 'path'
import { fileURLToPath } from 'url'
import { defineConfig } from 'vite'
import { compression, defineAlgorithm } from 'vite-plugin-compression2'
import { finalizeBuildArtifacts, litResolve } from './vite-plugins'

const __dirname = dirname(fileURLToPath(import.meta.url))
// Resolve lazy chunks and CSS assets relative to the bundle so the same
// distribution works in a local server, a rendered site and a document export.
const baseUrl = process.env.BASE_URL ?? './'

const ASSET_FILE_NAME_RULES = [
  ['src/views/dynamic.ts', 'views/dynamic[extname]'],
  ['src/views/edit.ts', 'views/edit[extname]'],
  ['src/views/graph.ts', 'views/graph[extname]'],
  ['src/themes/_base.ts', 'themes/base[extname]'],
  ['src/themes/_hhmi.ts', 'themes/hhmi[extname]'],
  ['src/themes/_latex.ts', 'themes/latex[extname]'],
  ['src/themes/_tufte.ts', 'themes/tufte[extname]'],
] as const

function assetFileName(assetInfo: { originalFileNames?: string[] }): string {
  const originalFileNames = assetInfo.originalFileNames ?? []
  const rule = ASSET_FILE_NAME_RULES.find(([sourceFile]) =>
    originalFileNames.some((fileName) => fileName.endsWith(sourceFile))
  )

  return rule?.[1] ?? '[name][extname]'
}

export default defineConfig({
  base: baseUrl,
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: true,
    target: 'es2020',
    rollupOptions: {
      input: {
        site: resolve(__dirname, 'src/site.ts'),
        'views/dynamic': resolve(__dirname, 'src/views/dynamic.ts'),
        'views/edit': resolve(__dirname, 'src/views/edit.ts'),
        'views/graph': resolve(__dirname, 'src/views/graph.ts'),
        'views/static': resolve(__dirname, 'src/views/static.ts'),
        'themes/init': resolve(__dirname, 'src/themes/init.js'),
        'themes/base': resolve(__dirname, 'src/themes/_base.ts'),
        'themes/hhmi': resolve(__dirname, 'src/themes/_hhmi.ts'),
        'themes/latex': resolve(__dirname, 'src/themes/_latex.ts'),
        'themes/tufte': resolve(__dirname, 'src/themes/_tufte.ts'),
      },
      output: {
        entryFileNames: '[name].js',
        chunkFileNames: '[name]-[hash].js',
        assetFileNames: assetFileName,
      },
    },
  },
  plugins: [
    litResolve(),
    compression({
      algorithms: [
        defineAlgorithm('brotliCompress', {
          params: { [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY },
        }),
      ],
    }),
    finalizeBuildArtifacts('dist'),
  ],
})
