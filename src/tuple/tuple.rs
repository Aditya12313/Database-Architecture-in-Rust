pub struct Tuple{
    data:Vec<u8>,
}
impl Tuple{
    pub fn new(data:Vec<u8>)->Self{
      return Self{data};
    }
    pub fn len(&self)->usize{
        return self.data.len();
    }
    pub fn bytes(&self)->&[u8]{
        return &self.data; // borrow the data to copy from tuple to page "You may look at my bytes." not "You now own my bytes."
    }
    
}