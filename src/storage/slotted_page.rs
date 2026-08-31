use crate::storage::page::Page;
use crate::storage::page_manager::PageHeader;
use crate::tuple::tuple::Tuple;
pub struct Slot{
    pub offset:u16,
    pub length:u16,
    pub isDeleted: bool,
}
pub struct SlottedPage{
    pub page:Page,
    pub header:PageHeader,
    pub slots:Vec<Slot>,
}
pub struct RID{
    pub page_id:u32,
    pub slot_id:u16,
}
impl SlottedPage{
    pub fn new(page_id:u32)->Self{
        return Self { page: Page::new(page_id), header: PageHeader::default(), slots: Vec::new() }
    }
    pub fn insert_tuple(&mut self,tuple:&Tuple)->RID{
        let tuple_size=tuple.len();
        self.header.free_space_offset=(self.header.free_space_offset)-(tuple_size as u16);
        let start= self.header.free_space_offset as usize;
        let end= start+tuple_size;
        self.page.data[start..end].copy_from_slice(tuple.bytes());
        let slot=Slot{
            offset:start as u16,
            length:tuple_size as u16,
            isDeleted:false
        };
        for (current_index, slot) in self.slots.iter_mut().enumerate() {

            if slot.isDeleted {

        *slot = Slot {
            offset: start as u16,
            length: tuple_size as u16,
            isDeleted: false,
        };

        return RID {
            page_id: self.page.p_id,
            slot_id: current_index as u16,
        };
    }
}
        self.slots.push(slot);
        self.header.slot_count+=1;
        let sid: u16=(self.slots.len()-1 )as u16;
        return RID{page_id:self.page.p_id,slot_id:sid};
    }
    pub fn free_space(&self)->usize{
        let slot_directory_size=self.slots.len()*std::mem::size_of::<Slot>();
        return self.header.free_space_offset as usize-std::mem::size_of::<PageHeader>()-                slot_directory_size
    }
    pub fn has_space(&self,tuple_size:usize)->bool{
            let required=tuple_size+std::mem::size_of::<Slot>();
            return required<=self.free_space();
        
    }
    pub fn get_tuple(&self,slot_id:usize)->Tuple{
        let slot=&self.slots[slot_id];
        let bytes=&self.page.data[slot.offset as usize .. (slot.offset+slot.length) as usize];
        return Tuple::new(bytes.to_vec());
    }
    pub fn find_slot(&self, name: &str) -> usize {
    let target = name.as_bytes();

    for (slot_id, slot) in self.slots.iter().enumerate() {

        if slot.isDeleted {
            continue;
        }

        let start = slot.offset as usize;
        let end = start + slot.length as usize;

        let tuple_data = &self.page.data[start..end];

        if tuple_data == target {
            return slot_id;
        }
    }

    return 0;
}
    pub fn delete_tuple(&mut self,slot_id:usize ){
        let  slot=&self.slots[slot_id as usize];
        let deleted_offset=slot.offset;
        let deleted_length=slot.length;
        let src_start=self.header.free_space_offset as usize;
        let src_end=deleted_offset as usize;
        let dest_start=src_start+deleted_length as usize;
        self.page.data.copy_within(src_start..src_end, dest_start);
        for slot in &mut self.slots{
            if slot.offset<deleted_offset{
                slot.offset+=deleted_length;
            }
        }
        self.header.free_space_offset+=deleted_length;
        self.slots[slot_id as usize].isDeleted=true
    }
    pub fn show_tuples(&self){
        println!("The Data is:");
        for (slot_id,slot) in self.slots.iter().enumerate(){
            if slot.isDeleted{continue;}
            let start=slot.offset as usize;
            let end=start+slot.length as usize;
            let data=&self.page.data[start..end] ;
            let name=String::from_utf8_lossy(data);
            println!("Slot {}->{}",slot_id,name);
        }
    }
}