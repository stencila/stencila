/**
 * Specification of a kernel
 *
 * See `stencila kernels list --as json` for available fields.
 */
export interface Kernel {
  name: string
  type: string
  languages: string[]
}

/**
 * A bus for Stencila system data
 *
 * Clients update these data when it changes on the system.
 * Components can listen for relevant updates and get the data
 * as needed.
 */
class Data extends EventTarget {
  private _kernels: Kernel[]

  constructor() {
    super()
    this._kernels = []
  }

  private emit(eventName: string) {
    const event = new CustomEvent(eventName)
    this.dispatchEvent(event)
  }

  get kernels(): Kernel[] {
    return this._kernels
  }

  set kernels(kernels: Kernel[]) {
    if (this._kernels !== kernels) {
      this._kernels = kernels
      this.emit('kernels')
    }
  }
}

export const data = new Data()
