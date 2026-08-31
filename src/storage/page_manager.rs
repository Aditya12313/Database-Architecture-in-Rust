use crate::storage::page::PAGE_SIZE;

pub struct PageHeader{
    pub slot_count:u16,
    pub free_space_offset:u16,
}

impl Default for PageHeader{
    fn default()->Self{
        return Self { slot_count: 0, free_space_offset: PAGE_SIZE as u16 }
    }
}