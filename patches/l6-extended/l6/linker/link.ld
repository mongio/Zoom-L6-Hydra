ENTRY(extended_start)
SECTIONS {
  . = PAYLOAD_BASE;
  .text : {
    KEEP(*(.text.patch_hook)) KEEP(*(.text.generated_hook_*))
    KEEP(*(.text.extended_start))
    *(.text*) *(.rodata*)
  }
  .patch_hooks : { KEEP(*(.patch_hooks)) }
  .state (NOLOAD) : { *(.data*) *(.bss*) }
  ASSERT(SIZEOF(.state) == 0, "the L6 MAIN image is read-only: state goes in the heap")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }
}
