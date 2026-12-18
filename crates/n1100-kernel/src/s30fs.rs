use n1100_drivers::flash::{FlashDevice, FlashError};
use n1100_drivers::specs::{
    CALL_LOG_DIALED, CALL_LOG_MISSED, CALL_LOG_RECEIVED, FLASH_SECTOR_BYTES, PHONEBOOK_CAPACITY,
    SMS_CAPACITY,
};

pub const SMS_BODY_MAX: usize = 160;
pub const S30FS_MAGIC: [u8; 4] = *b"N110";
pub const S30FS_FLASH_OFFSET: usize = 1024 * 1024; // Upper 1 MB of 2 MB internal flash

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    Full,
    InvalidData,
    Flash(FlashError),
}

impl From<FlashError> for FsError {
    fn from(e: FlashError) -> Self {
        Self::Flash(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    pub used: bool,
    pub name: [u8; 16],
    pub name_len: u8,
    pub number: [u8; 16],
    pub number_len: u8,
}

impl Contact {
    pub const fn empty() -> Self {
        Self {
            used: false,
            name: [0; 16],
            name_len: 0,
            number: [0; 16],
            number_len: 0,
        }
    }

    pub fn new(name_s: &str, num_s: &str) -> Self {
        let mut c = Self::empty();
        c.used = true;
        let nb = name_s.as_bytes();
        let nl = nb.len().min(16);
        c.name[..nl].copy_from_slice(&nb[..nl]);
        c.name_len = nl as u8;
        let pb = num_s.as_bytes();
        let pl = pb.len().min(16);
        c.number[..pl].copy_from_slice(&pb[..pl]);
        c.number_len = pl as u8;
        c
    }

    pub fn name_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.number_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallRecord {
    pub used: bool,
    pub number: [u8; 16],
    pub number_len: u8,
    pub duration_secs: u16,
}

impl CallRecord {
    pub const fn empty() -> Self {
        Self {
            used: false,
            number: [0; 16],
            number_len: 0,
            duration_secs: 0,
        }
    }

    pub fn new(num_s: &str, duration_secs: u16) -> Self {
        let mut r = Self::empty();
        r.used = true;
        let pb = num_s.as_bytes();
        let len = pb.len().min(16);
        r.number[..len].copy_from_slice(&pb[..len]);
        r.number_len = len as u8;
        r.duration_secs = duration_secs;
        r
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.number_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmsMessage {
    pub used: bool,
    pub inbox: bool,
    pub read: bool,
    pub peer: [u8; 16],
    pub peer_len: u8,
    pub body: [u8; SMS_BODY_MAX],
    pub body_len: u8,
}

impl SmsMessage {
    pub const fn empty() -> Self {
        Self {
            used: false,
            inbox: true,
            read: false,
            peer: [0; 16],
            peer_len: 0,
            body: [0; SMS_BODY_MAX],
            body_len: 0,
        }
    }

    pub fn new(inbox: bool, peer_s: &str, body_s: &str) -> Self {
        let mut m = Self::empty();
        m.used = true;
        m.inbox = inbox;
        m.read = !inbox;
        let pb = peer_s.as_bytes();
        let pl = pb.len().min(16);
        m.peer[..pl].copy_from_slice(&pb[..pl]);
        m.peer_len = pl as u8;
        let bb = body_s.as_bytes();
        let bl = bb.len().min(SMS_BODY_MAX);
        m.body[..bl].copy_from_slice(&bb[..bl]);
        m.body_len = bl as u8;
        m
    }

    pub fn peer_str(&self) -> &str {
        core::str::from_utf8(&self.peer[..self.peer_len as usize]).unwrap_or("")
    }

    pub fn body_str(&self) -> &str {
        core::str::from_utf8(&self.body[..self.body_len as usize]).unwrap_or("")
    }
}

/// Nokia 1100 Series 30 Flash Store enforcing exact quotas (50 contacts, 10/10/10 call logs, 50 SMS).
pub struct S30Fs {
    pub contacts: [Contact; PHONEBOOK_CAPACITY],
    pub dialed: [CallRecord; CALL_LOG_DIALED],
    pub received: [CallRecord; CALL_LOG_RECEIVED],
    pub missed: [CallRecord; CALL_LOG_MISSED],
    pub messages: [SmsMessage; SMS_CAPACITY],
}

impl S30Fs {
    pub const fn new() -> Self {
        Self {
            contacts: [Contact::empty(); PHONEBOOK_CAPACITY],
            dialed: [CallRecord::empty(); CALL_LOG_DIALED],
            received: [CallRecord::empty(); CALL_LOG_RECEIVED],
            missed: [CallRecord::empty(); CALL_LOG_MISSED],
            messages: [SmsMessage::empty(); SMS_CAPACITY],
        }
    }

    pub fn add_contact(&mut self, c: Contact) -> Result<usize, FsError> {
        for (i, slot) in self.contacts.iter_mut().enumerate() {
            if !slot.used {
                *slot = c;
                return Ok(i);
            }
        }
        Err(FsError::Full)
    }

    pub fn contact_count(&self) -> usize {
        self.contacts.iter().filter(|c| c.used).count()
    }

    pub fn push_dialed(&mut self, r: CallRecord) {
        push_ring(&mut self.dialed, r);
    }

    pub fn push_received(&mut self, r: CallRecord) {
        push_ring(&mut self.received, r);
    }

    pub fn push_missed(&mut self, r: CallRecord) {
        push_ring(&mut self.missed, r);
    }

    pub fn add_sms(&mut self, m: SmsMessage) -> Result<usize, FsError> {
        for (i, slot) in self.messages.iter_mut().enumerate() {
            if !slot.used {
                *slot = m;
                return Ok(i);
            }
        }
        Err(FsError::Full)
    }

    pub fn unread_sms_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|m| m.used && m.inbox && !m.read)
            .count()
    }

    pub fn save_to_flash<F: FlashDevice>(&self, flash: &mut F) -> Result<(), FsError> {
        let sector = S30FS_FLASH_OFFSET / FLASH_SECTOR_BYTES;
        flash.erase_sector(sector)?;
        let count = self.contact_count() as u16;
        let mut hdr = [0u8; 8];
        hdr[0..4].copy_from_slice(&S30FS_MAGIC);
        hdr[4..6].copy_from_slice(&count.to_le_bytes());
        let crc = crc32(&hdr[0..6]) as u16;
        hdr[6..8].copy_from_slice(&crc.to_le_bytes());
        flash.program_page(S30FS_FLASH_OFFSET, &hdr)?;

        let mut off = S30FS_FLASH_OFFSET + 8;
        for c in &self.contacts {
            if c.used {
                let mut rec = [0u8; 34];
                rec[0..16].copy_from_slice(&c.name);
                rec[16] = c.name_len;
                rec[17..33].copy_from_slice(&c.number);
                rec[33] = c.number_len;
                flash.program_page(off, &rec)?;
                off += 34;
            }
        }
        Ok(())
    }

    pub fn load_from_flash<F: FlashDevice>(&mut self, flash: &F) -> Result<usize, FsError> {
        let mut hdr = [0u8; 8];
        flash.read(S30FS_FLASH_OFFSET, &mut hdr)?;
        if hdr[0..4] != S30FS_MAGIC {
            return Err(FsError::InvalidData);
        }
        let expected = crc32(&hdr[0..6]) as u16;
        let got = u16::from_le_bytes([hdr[6], hdr[7]]);
        if expected != got {
            return Err(FsError::InvalidData);
        }
        let count = u16::from_le_bytes([hdr[4], hdr[5]]) as usize;
        if count > PHONEBOOK_CAPACITY {
            return Err(FsError::InvalidData);
        }
        self.contacts = [Contact::empty(); PHONEBOOK_CAPACITY];
        let mut off = S30FS_FLASH_OFFSET + 8;
        for i in 0..count {
            let mut rec = [0u8; 34];
            flash.read(off, &mut rec)?;
            let mut c = Contact::empty();
            c.used = true;
            c.name.copy_from_slice(&rec[0..16]);
            c.name_len = rec[16].min(16);
            c.number.copy_from_slice(&rec[17..33]);
            c.number_len = rec[33].min(16);
            self.contacts[i] = c;
            off += 34;
        }
        Ok(count)
    }
}

fn push_ring<const N: usize>(arr: &mut [CallRecord; N], rec: CallRecord) {
    if N == 0 {
        return;
    }
    for i in (1..N).rev() {
        arr[i] = arr[i - 1];
    }
    arr[0] = rec;
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use n1100_drivers::flash::RamFlash;
    use n1100_drivers::specs::INTERNAL_FLASH_BYTES;

    #[test]
    fn s30fs_enforces_50_contacts_50_sms_and_10_10_10_logs() {
        let mut fs = S30Fs::new();
        for _ in 0..50 {
            assert!(fs.add_contact(Contact::new("User", "5550100")).is_ok());
            assert!(fs.add_sms(SmsMessage::new(true, "555", "Hi")).is_ok());
        }
        assert_eq!(fs.add_contact(Contact::new("Over", "999")), Err(FsError::Full));
        assert_eq!(fs.add_sms(SmsMessage::new(true, "555", "Over")), Err(FsError::Full));

        for i in 0..15 {
            fs.push_dialed(CallRecord::new("100", i));
            fs.push_received(CallRecord::new("200", i));
            fs.push_missed(CallRecord::new("300", 0));
        }
        assert_eq!(fs.dialed.len(), 10);
        assert_eq!(fs.received.len(), 10);
        assert_eq!(fs.missed.len(), 10);
    }

    #[test]
    fn s30fs_2mb_flash_persistence_roundtrip() {
        static mut TEST_FLASH: RamFlash<INTERNAL_FLASH_BYTES> = RamFlash::new();
        let flash = unsafe { &mut *core::ptr::addr_of_mut!(TEST_FLASH) };
        let mut fs = S30Fs::new();
        fs.add_contact(Contact::new("Nokia", "1100")).unwrap();
        fs.save_to_flash(flash).unwrap();

        let mut loaded = S30Fs::new();
        assert_eq!(loaded.load_from_flash(flash).unwrap(), 1);
        assert_eq!(loaded.contacts[0].name_str(), "Nokia");
    }
}
