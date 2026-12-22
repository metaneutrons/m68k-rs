// SPDX-License-Identifier: MIT

use m68k::{AddressBus, CpuCore, CpuType, LinearMemoryBus, NoOpHleHandler, StepResult};

struct TimedBus {
    fallthroughs: Vec<u8>,
    memory: LinearMemoryBus,
    pins: Option<u8>,
    sample: Option<u8>,
}

impl AddressBus for TimedBus {
    fn read_byte(&mut self, a: u32) -> u8 {
        self.memory.read_byte(a)
    }
    fn read_word(&mut self, a: u32) -> u16 {
        if let Some(level) = self.pins {
            self.sample = Some(level);
        }
        self.memory.read_word(a)
    }
    fn read_long(&mut self, a: u32) -> u32 {
        self.memory.read_long(a)
    }
    fn write_byte(&mut self, a: u32, v: u8) {
        self.memory.write_byte(a, v);
    }
    fn ipl_branch_fallthrough(&mut self, displacement_byte: u8) {
        self.fallthroughs.push(displacement_byte);
    }
    fn write_word(&mut self, a: u32, v: u16) {
        self.memory.write_word(a, v);
    }
    fn write_long(&mut self, a: u32, v: u32) {
        self.memory.write_long(a, v);
    }
    fn begin_instruction_fetches(&mut self) {
        self.sample = None;
    }
    fn ipl_hold_sample(&mut self) {
        // The device deasserts its request just after the polling access.
        self.pins = Some(0);
    }
    fn sampled_ipl(&self) -> Option<u8> {
        self.sample
    }
}

fn fixture(opcode: u16, pins: Option<u8>) -> (CpuCore, TimedBus) {
    let mut memory = LinearMemoryBus::new(0x1000);
    memory.write_long(26 * 4, 0x200);
    memory.write_word(0x100, opcode);
    memory.write_word(0x102, 0x4e71); // NOP
    let mut cpu = CpuCore::new();
    cpu.set_cpu_type(CpuType::M68000);
    cpu.set_sr(0x2000);
    cpu.set_sp(0x1000);
    cpu.pc = 0x100;
    (
        cpu,
        TimedBus {
            fallthroughs: Vec::new(),
            memory,
            pins,
            sample: None,
        },
    )
}

fn step(cpu: &mut CpuCore, bus: &mut TimedBus, hle: bool) -> StepResult {
    if hle {
        cpu.step_with_hle_handler(bus, &mut NoOpHleHandler)
    } else {
        cpu.step(bus)
    }
}

#[test]
fn single_step_distinguishes_a_missing_ipl_sample_from_level_zero() {
    for hle in [false, true] {
        for (initial, sampled, clocks, pc) in [
            (0, Some(2), 48, 0x200),
            (2, Some(0), 4, 0x102),
            (2, None, 48, 0x200),
            (0, None, 4, 0x102),
        ] {
            let (mut cpu, mut bus) = fixture(0x4e71, sampled); // NOP
            cpu.set_irq(initial);
            assert_eq!(step(&mut cpu, &mut bus, hle).cycles(), Some(clocks));
            assert_eq!(cpu.pc, pc);
        }
    }
}

#[test]
fn only_falling_through_a_68000_branch_marks_the_refill() {
    for hle in [false, true] {
        // Z clear. DBF falls through on expiry and DBT on a true condition.
        for (opcode, counter, marker, next_pc) in [
            (0x6702, 0, Some(2), 0x102),
            (0x6700, 0, Some(0), 0x104),
            (0x67ff, 0, Some(0xff), 0x102),
            (0x6602, 0, None, 0x104),
            (0x51c8, 0, Some(0), 0x104),
            (0x51c8, 1, None, 0x106),
            (0x50c8, 1, Some(0), 0x104),
        ] {
            let (mut cpu, mut bus) = fixture(opcode, None);
            cpu.dar[0] = counter;
            bus.memory.write_word(0x102, 4);
            step(&mut cpu, &mut bus, hle);
            assert_eq!(cpu.pc, next_pc, "opcode {opcode:04x}");
            assert_eq!(bus.fallthroughs, marker.as_slice(), "opcode {opcode:04x}");
        }
        let (mut cpu, mut bus) = fixture(0x6702, None);
        cpu.set_cpu_type(CpuType::M68010);
        step(&mut cpu, &mut bus, hle);
        assert!(bus.fallthroughs.is_empty());
    }
}

#[test]
fn interrupt_entry_uses_the_held_level_even_if_the_request_drops() {
    for hle in [false, true] {
        // NOT.L D0 polls on the final prefetch, before two internal clocks.
        let (mut cpu, mut bus) = fixture(0x4680, Some(2));
        let result = step(&mut cpu, &mut bus, hle);
        assert_eq!(bus.pins, Some(0));
        assert_eq!(result.cycles(), Some(6 + 44));
        assert_eq!(cpu.pc, 0x200);
        assert_eq!(bus.memory.read_long(cpu.sp() + 2), 0x102);
    }
}

#[test]
fn second_nop_without_a_poll_does_not_reuse_the_first_sample() {
    for hle in [false, true] {
        let (mut cpu, mut bus) = fixture(0x4e71, Some(0));
        cpu.set_irq(2);
        assert_eq!(step(&mut cpu, &mut bus, hle).cycles(), Some(4));
        assert_eq!(cpu.pc, 0x102);

        bus.pins = None;
        cpu.set_irq(2);
        assert_eq!(step(&mut cpu, &mut bus, hle).cycles(), Some(48));
        assert_eq!(cpu.pc, 0x200);
        assert_eq!(bus.memory.read_long(cpu.sp() + 2), 0x104);
    }
}
