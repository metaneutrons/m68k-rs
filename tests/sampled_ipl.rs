// SPDX-License-Identifier: MIT

use m68k::{AddressBus, CpuCore, CpuType, LinearMemoryBus, NoOpHleHandler};

struct TimedBus(LinearMemoryBus, u32);

impl AddressBus for TimedBus {
    fn read_byte(&mut self, a: u32) -> u8 {
        self.0.read_byte(a)
    }
    fn read_word(&mut self, a: u32) -> u16 {
        self.0.read_word(a)
    }
    fn read_long(&mut self, a: u32) -> u32 {
        self.0.read_long(a)
    }
    fn write_byte(&mut self, a: u32, v: u8) {
        self.0.write_byte(a, v);
    }
    fn write_word(&mut self, a: u32, v: u16) {
        self.0.write_word(a, v);
    }
    fn write_long(&mut self, a: u32, v: u32) {
        self.0.write_long(a, v);
    }
    fn sampled_ipl(&self, _: u32) -> u32 {
        self.1
    }
}

#[test]
fn single_step_uses_the_bus_sample_in_both_directions() {
    for hle in [false, true] {
        for (initial, sampled, clocks, pc) in [(0, 2, 48, 0x200), (2, 0, 4, 0x102)] {
            let mut bus = TimedBus(LinearMemoryBus::new(0x1000), sampled);
            bus.write_long(26 * 4, 0x200);
            bus.write_word(0x100, 0x4e71); // NOP
            let mut cpu = CpuCore::new();
            cpu.set_cpu_type(CpuType::M68000);
            cpu.set_sr(0x2000);
            cpu.set_sp(0x1000);
            cpu.pc = 0x100;
            cpu.set_irq(initial);
            let result = if hle {
                cpu.step_with_hle_handler(&mut bus, &mut NoOpHleHandler)
            } else {
                cpu.step(&mut bus)
            };
            assert_eq!(result.cycles(), Some(clocks));
            assert_eq!(cpu.pc, pc);
        }
    }
}
