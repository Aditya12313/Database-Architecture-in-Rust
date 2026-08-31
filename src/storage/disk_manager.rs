use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::fs::OpenOptions;
use crate::storage::page::*; 
pub struct DiskManager{
    file:File,
}
impl DiskManager{
pub fn new()->std::io::Result<Self>{
    let file=OpenOptions::new().read(true).write(true).open("toydb.db")?;
    return Ok(Self{file});
}
pub fn write_page(&mut self,p_id:u32,data:&[u8])-> std::io::Result<()>{
    let offset=p_id as u64 * PAGE_SIZE as u64;
    self.file.seek(SeekFrom::Start(offset))?;
    self.file.write_all(data)?;
    Ok(())
}

}