import { defineEcConfig } from 'astro-expressive-code'
import { addClassName, select } from 'astro-expressive-code/hast'
import { pluginLineNumbers } from '@expressive-code/plugin-line-numbers'

export default defineEcConfig({
  plugins: [
    pluginLineNumbers(),
    {
      name: 'Exercise paths',
      hooks: {
        postprocessRenderedBlock({ codeBlock, renderData }) {
          const path = codeBlock.props.title
          if (!path || !/^(exercises|solutions)\/.+\.rs$/.test(path)) return

          const title = select('figcaption .title', renderData.blockAst)
          if (!title) return
          addClassName(title, 'exercise-path')
          title.properties.title = path
        },
      },
      baseStyles: `
        .exercise-path {
          /* 为全屏按钮预留空间，从左侧省略路径以保留文件名。 */
          margin-right: 2.75rem;
          direction: rtl;
          text-align: left;
          white-space: nowrap;
          text-overflow: ellipsis;
          user-select: all;
        }
      `,
    },
  ],
})
