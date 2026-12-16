/* STM32F401CC (Blackpill): 256K flash, 64K RAM */
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 256K
  RAM   : ORIGIN = 0x20000000, LENGTH = 64K
}

/* RMK's storage needs two equally sized flash sectors. The F401's 16K sectors 1
   and 2 (0x08004000..0x0800C000) are used for it (see STORAGE_* in central.rs), so
   only the vector table stays in sector 0 and the code starts in sector 3. */
_stext = ORIGIN(FLASH) + 48K;
