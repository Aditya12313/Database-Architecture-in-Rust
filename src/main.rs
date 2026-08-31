mod storage;
mod tuple;
mod common;
use std::io;
use toy_db::storage::disk_manager::DiskManager;
use toy_db::storage::{disk_manager, slotted_page};

use crate::storage::slotted_page::{*};
use crate::tuple::tuple::Tuple;
fn main(){
    let mut disk_manager=DiskManager::new().expect("Failed to open Database");
   let mut slotted_page=SlottedPage::new(0);
    loop {
    let mut operation = String::new();

    println!("\nChoose an operation:");
    println!("i -> Insert Tuple");
    println!("d -> Delete Tuple");
     println!("s -> See Inserted Tuples");
    println!("q -> Quit");

    io::stdin()
        .read_line(&mut operation)
        .expect("Failed to read input");

    match operation.trim() {
        "i" => {
            let mut input = String::new();

            println!("Enter first name:");

            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read input");

            let input = input.trim();

            let tuple = Tuple::new(input.as_bytes().to_vec());

            let rid = slotted_page.insert_tuple(&tuple);
            disk_manager.write_page(
               rid.page_id , &slotted_page.page.data) .expect("Failed to write page");
            println!(
                "Inserted {} at (Page {}, Slot {})",
                input,
                rid.page_id,
                rid.slot_id
            );
        }

        "d" => {
           let mut input = String::new();

            println!("Enter first name:");

            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read input");

            let input = input.trim();
            let slot_id=slotted_page.find_slot(input);
                
            slotted_page.delete_tuple(slot_id );

            println!("Tuple deleted.");
        }

        "q" => {
            println!("Exiting ToyDB...");
            break;
        }
        "s"=>{
            slotted_page.show_tuples();
        }
        _ => {
            println!("Invalid operation. Use i, d or q.");
        }
    }
}

      

       
    }
