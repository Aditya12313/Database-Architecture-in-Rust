pub const PAGE_SIZE:usize=4096;
pub struct Page{
    pub p_id:u32,
    pub data:[u8;PAGE_SIZE],
}

impl Page{
    pub fn new(page_id:u32)->Self{
        return Self { p_id: page_id, data: [0;PAGE_SIZE] };
    }
}