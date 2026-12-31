#ifndef STENCILA_CODE_ANALYSIS_COMPAT_H
#define STENCILA_CODE_ANALYSIS_COMPAT_H

#if !defined(__wasm32__)
#error "This compatibility header is for wasm32 only"
#endif

/* R includes wctype.h before stdbool.h. */
#include <stdbool.h>

#endif
