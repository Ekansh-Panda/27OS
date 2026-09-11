//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//! WHY THIS MAKES LINUX OBSOLETE:
//! Linux relies on complex, legacy-laden memory segmentation models mixed with paging.
//! 27OS uses a highly constrained, minimal GDT strictly to set up safe Interrupt Stack Tables (IST)
//! and to provide mathematically sound User Code/Data segments for the Ring 3 transition.

use x86_64::structures::tss::TaskStateSegment;
use x86_64::structures::gdt::{GlobalDescriptorTable, Descriptor, SegmentSelector};
use x86_64::VirtAddr;
use spin::Lazy;

pub const DOUBLE_FAULT_IST_INDEX: u16 = 0;

static TSS: Lazy<TaskStateSegment> = Lazy::new(|| {
    let mut tss = TaskStateSegment::new();
    tss.interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize] = {
        const STACK_SIZE: usize = 4096 * 5;
        static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];

        let stack_start = VirtAddr::from_ptr(&raw const STACK as *const u8);
        stack_start + STACK_SIZE as u64
    };
    tss
});

#[derive(Debug, Clone, Copy)]
pub struct Selectors {
    pub kernel_code_selector: SegmentSelector,
    pub kernel_data_selector: SegmentSelector,
    pub user_data_selector: SegmentSelector,
    pub user_code_selector: SegmentSelector,
    pub tss_selector: SegmentSelector,
}

static GDT: Lazy<(GlobalDescriptorTable, Selectors)> = Lazy::new(|| {
    let mut gdt = GlobalDescriptorTable::new();
    let kernel_code_selector = gdt.append(Descriptor::kernel_code_segment());
    let kernel_data_selector = gdt.append(Descriptor::kernel_data_segment());
    
    // To transition to Ring 3, we must have User Data and User Code segments.
    // Descriptor Privilege Level (DPL) is set to 3.
    let user_data_selector = gdt.append(Descriptor::user_data_segment());
    let user_code_selector = gdt.append(Descriptor::user_code_segment());
    
    let tss_selector = gdt.append(Descriptor::tss_segment(&TSS));
    
    (gdt, Selectors { 
        kernel_code_selector, 
        kernel_data_selector, 
        user_data_selector, 
        user_code_selector, 
        tss_selector 
    })
});

pub fn init() {
    use x86_64::instructions::segmentation::{CS, Segment, DS, ES, FS, GS, SS};
    use x86_64::instructions::tables::load_tss;

    GDT.0.load();
    unsafe {
        CS::set_reg(GDT.1.kernel_code_selector);
        DS::set_reg(GDT.1.kernel_data_selector);
        ES::set_reg(GDT.1.kernel_data_selector);
        FS::set_reg(GDT.1.kernel_data_selector);
        GS::set_reg(GDT.1.kernel_data_selector);
        SS::set_reg(GDT.1.kernel_data_selector);
        load_tss(GDT.1.tss_selector);
    }
}

pub fn get_selectors() -> Selectors {
    GDT.1
}
