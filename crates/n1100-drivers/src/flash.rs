use crate::mmio_map;
use crate::specs::{FLASH_SECTOR_BYTES, FLASH_SECTOR_COUNT, INTERNAL_FLASH_BYTES};
use n1100_arch::mmio::ReadWrite;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashError {
    OutOfBounds,
    HardwareFault,
}

pub trait FlashDevice {
    fn capacity_bytes(&self) -> usize {
        INTERNAL_FLASH_BYTES
    }
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError>;
    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError>;
    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError>;
}

pub struct NorFlashMmio {
    cmd: ReadWrite<u32>,
    addr: ReadWrite<u32>,
    data: ReadWrite<u32>,
    status: ReadWrite<u32>,
}

impl NorFlashMmio {
    pub const fn new() -> Self {
        Self {
            cmd: ReadWrite::new(mmio_map::FLASH_BASE),
            addr: ReadWrite::new(mmio_map::FLASH_BASE + 4),
            data: ReadWrite::new(mmio_map::FLASH_BASE + 8),
            status: ReadWrite::new(mmio_map::FLASH_BASE + 12),
        }
    }

    fn wait_ready(&self) -> Result<(), FlashError> {
        for _ in 0..100_000 {
            let st = unsafe { self.status.read() };
            if (st & 0x02) != 0 {
                return Err(FlashError::HardwareFault);
            }
            if (st & 0x01) == 0 {
                return Ok(());
            }
        }
        Err(FlashError::HardwareFault)
    }
}

impl FlashDevice for NorFlashMmio {
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > INTERNAL_FLASH_BYTES {
            return Err(FlashError::OutOfBounds);
        }
        for (i, b) in buf.iter_mut().enumerate() {
            unsafe {
                self.addr.write((offset + i) as u32);
                self.cmd.write(0x01);
                *b = (self.data.read() & 0xFF) as u8;
            }
        }
        Ok(())
    }

    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError> {
        if sector_index >= FLASH_SECTOR_COUNT {
            return Err(FlashError::OutOfBounds);
        }
        unsafe {
            self.addr.write((sector_index * FLASH_SECTOR_BYTES) as u32);
            self.cmd.write(0x02);
        }
        self.wait_ready()
    }

    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > INTERNAL_FLASH_BYTES {
            return Err(FlashError::OutOfBounds);
        }
        for (i, &b) in data.iter().enumerate() {
            unsafe {
                self.addr.write((offset + i) as u32);
                self.data.write(b as u32);
                self.cmd.write(0x03);
            }
            self.wait_ready()?;
        }
        Ok(())
    }
}

pub struct RamFlash<const N: usize> {
    pub bytes: [u8; N],
}

impl<const N: usize> RamFlash<N> {
    pub const fn new() -> Self {
        Self { bytes: [0xFF; N] }
    }
}

impl<const N: usize> FlashDevice for RamFlash<N> {
    fn capacity_bytes(&self) -> usize {
        N
    }

    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > N {
            return Err(FlashError::OutOfBounds);
        }
        buf.copy_from_slice(&self.bytes[offset..offset + buf.len()]);
        Ok(())
    }

    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError> {
        let start = sector_index * FLASH_SECTOR_BYTES;
        if start + FLASH_SECTOR_BYTES > N {
            return Err(FlashError::OutOfBounds);
        }
        for b in &mut self.bytes[start..start + FLASH_SECTOR_BYTES] {
            *b = 0xFF;
        }
        Ok(())
    }

    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > N {
            return Err(FlashError::OutOfBounds);
        }
        for (dst, &src) in self.bytes[offset..offset + data.len()]
            .iter_mut()
            .zip(data.iter())
        {
            *dst &= src;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nor_flash_erase_and_program() {
        let mut f = RamFlash::<8192>::new();
        f.program_page(0, &[0x11, 0x00]).unwrap();
        let mut out = [0u8; 2];
        f.read(0, &mut out).unwrap();
        assert_eq!(out, [0x11, 0x00]);
        f.erase_sector(0).unwrap();
        f.read(0, &mut out).unwrap();
        assert_eq!(out, [0xFF, 0xFF]);
    }
}
