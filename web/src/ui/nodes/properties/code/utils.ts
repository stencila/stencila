import { Diagnostic } from '@codemirror/lint'
import { EditorView, KeyBinding } from '@codemirror/view'

import { CompilationMessage } from '../../../../nodes/compilation-message'
import { ExecutionMessage } from '../../../../nodes/execution-message'
export const createLinterDiagnostics = (
  view: EditorView,
  messages: (CompilationMessage | ExecutionMessage)[]
): Diagnostic[] => {
  const doc = view.state.doc
  return messages.map((msg): Diagnostic => {
    let from = 0
    let to = doc.length
    if (msg.codeLocation) {
      const [startLine, startCol, endLine, endCol] = msg.codeLocation
      if (startLine >= 0) {
        const startLineInfo = doc.line(startLine + 1)
        from =
          startCol >= 0 ? startLineInfo.from + startCol : startLineInfo.from
        if (endLine >= 0) {
          const endLineInfo = doc.line(endLine + 1)
          to = endCol >= 0 ? endLineInfo.from + endCol : endLineInfo.to
        } else {
          to = startLineInfo.to
        }
      }
    }

    const level = msg.level
    const severity =
      level === 'Error' || level === 'Exception'
        ? 'error'
        : level === 'Warning'
          ? 'warning'
          : 'info'

    const message = `${msg.errorType ?? level}: ${msg.message}`

    return {
      from,
      to,
      severity,
      message,
    }
  })
}

/**
 * Clipboard keybindings for embedded code editors
 */
export const clipBoardKeyBindings = [
  {
    key: 'Mod-c',
    run: () => {
      const text = window.getSelection()?.toString() || ''
      navigator.clipboard.writeText(text)
      return true // Use Clipboard API to copy text
    },
  },
  {
    key: 'Mod-x',
    run: (view: EditorView) => {
      const selectedText = window.getSelection()?.toString() || ''
      navigator.clipboard.writeText(selectedText) // Write selected text to clipboard

      // If text is selected, delete it after cutting
      if (view.state.selection.main.empty) {
        return false // Don't cut if there's no selection
      }
      view.dispatch({
        changes: {
          from: view.state.selection.main.from,
          to: view.state.selection.main.to,
          insert: '',
        },
        userEvent: 'delete.cut',
      })
      return true // Cut successful
    },
  },
  {
    key: 'Mod-v',
    run: async (view: EditorView) => {
      const text = await navigator.clipboard.readText() // Use Clipboard API to get clipboard content

      // Insert the clipboard content at the cursor position
      view.dispatch({
        changes: {
          from: view.state.selection.main.from,
          to: view.state.selection.main.from,
          insert: text,
        },
        userEvent: 'input.paste',
      })
      return true // Paste successful
    },
  },
] as KeyBinding[]
