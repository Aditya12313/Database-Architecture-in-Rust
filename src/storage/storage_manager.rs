use crate::{storage::slotted_page::SlottedPage, tuple::tuple::{ Tuple}};

pub struct StorageManager{
    pages:Vec<SlottedPage>,
}
impl StorageManager {
    pub fn insert(&mut self , tuple:&Tuple){
        let last_page=self.pages.last_mut().unwrap();
        if last_page.has_space(tuple.len()){
            last_page.insert_tuple(tuple);
        }
        else{
            let new_page_id=self.pages.len() as usize;
            let mut new_page=SlottedPage::new(new_page_id as u32);
            new_page.insert_tuple(tuple);
            self.pages.push(new_page);
        }
    }
}