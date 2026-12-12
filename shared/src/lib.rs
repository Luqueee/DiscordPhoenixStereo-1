//! Vendored from 99f9/PhoenixStereo (MIT, see LICENSE.upstream): Opus CTL constants, x86-64
//! prologue length decoder and the `phoenix_stereo.ini` config. The Windows-only resolver,
//! overlay and update checker are not included.

/// Standard libopus 1.5.2 encoder CTL request IDs (verified in discord_media.exe).
pub mod opus {
    pub const OPUS_SET_BITRATE: i32 = 4002;       // 0xFA2
    pub const OPUS_SET_MAX_BANDWIDTH: i32 = 4004; // 0xFA4
    pub const OPUS_SET_VBR: i32 = 4006;           // 0xFA6
    pub const OPUS_SET_BANDWIDTH: i32 = 4008;     // 0xFA8
    pub const OPUS_SET_COMPLEXITY: i32 = 4010;    // 0xFAA
    pub const OPUS_SET_INBAND_FEC: i32 = 4012;    // 0xFAC
    pub const OPUS_SET_DTX: i32 = 4016;           // 0xFB0
    pub const OPUS_SET_FORCE_CHANNELS: i32 = 4022;// 0xFB6
    pub const OPUS_SET_SIGNAL: i32 = 4024;        // 0xFB8
    pub const OPUS_SET_LSB_DEPTH: i32 = 4036;     // 0xFC4
    pub const OPUS_SET_FORCE_MODE: i32 = 11002;   // 0x2AFA

    pub const OPUS_AUTO: usize = (-1000isize) as usize;
    pub const OPUS_BANDWIDTH_FULLBAND: usize = 1105;
    pub const OPUS_SIGNAL_MUSIC: usize = 3002;
    pub const MODE_CELT_ONLY: usize = 1002;
    pub const OPUS_APPLICATION_AUDIO: i32 = 2049;
    /// Fixed maximum Opus stereo bitrate (510 kbps).
    pub const FIXED_BITRATE_BPS: u32 = 510_000;
}

/// Minimal x86_64 instruction-length decoder (covering MSVC/LLVM Rust prologues).
/// Returns `None` for unsupported opcodes, direct relative branches (`E8`/`E9`),
/// or RIP-relative memory operands (`mod=0, rm=5`) that cannot be copied raw into a trampoline.
fn insn_len_no_rip(code: &[u8]) -> Option<usize> {
    let mut i = 0usize;

    // Legacy prefixes
    while i < code.len() && matches!(code[i], 0x66 | 0x67 | 0xF0 | 0xF2 | 0xF3 | 0x2E | 0x3E) {
        i += 1;
        if i > 4 {
            return None;
        }
    }
    if i >= code.len() {
        return None;
    }

    // Optional REX prefix
    let mut rex = 0u8;
    if (code[i] & 0xF0) == 0x40 {
        rex = code[i];
        i += 1;
        if i >= code.len() {
            return None;
        }
    }
    let rex_w = (rex & 0x08) != 0;

    let op = code[i];
    i += 1;

    match op {
        // push/pop reg, nop, ret
        0x50..=0x5F | 0x90 | 0xC3 => Some(i),
        // push imm8 / mov r8, imm8
        0x6A | 0xB0..=0xB7 => (i + 1 <= code.len()).then_some(i + 1),
        // push imm32
        0x68 => (i + 4 <= code.len()).then_some(i + 4),
        // mov reg, imm32 / movabs reg, imm64
        0xB8..=0xBF => {
            let imm = if rex_w { 8 } else { 4 };
            (i + imm <= code.len()).then_some(i + imm)
        }
        // Two-byte opcode 0F xx
        0x0F => {
            if i >= code.len() {
                return None;
            }
            let op2 = code[i];
            i += 1;
            match op2 {
                // movzx / movsx / movups / movaps / movdqa / imul / cmovcc
                0x10 | 0x11 | 0x28 | 0x29 | 0x40..=0x4F | 0xAF | 0xB6 | 0xB7 | 0xBE | 0xBF => {
                    modrm_len_no_rip(code, i)
                }
                _ => None,
            }
        }
        // ALU r/m, imm8 / mov r/m8, imm8
        0x83 | 0xC6 => modrm_len_no_rip(code, i).and_then(|n| (n + 1 <= code.len()).then_some(n + 1)),
        // ALU r/m, imm32 / mov r/m, imm32
        0x81 | 0xC7 => modrm_len_no_rip(code, i).and_then(|n| (n + 4 <= code.len()).then_some(n + 4)),
        // mov / lea / add / sub / xor / cmp / test / and / or with ModR/M
        0x00..=0x03
        | 0x08..=0x0B
        | 0x20..=0x23
        | 0x28..=0x2B
        | 0x30..=0x33
        | 0x38..=0x3B
        | 0x63
        | 0x84..=0x8B
        | 0x8D => modrm_len_no_rip(code, i),
        _ => None,
    }
}

fn modrm_len_no_rip(code: &[u8], mut i: usize) -> Option<usize> {
    if i >= code.len() {
        return None;
    }
    let modrm = code[i];
    i += 1;
    let md = modrm >> 6;
    let rm = modrm & 7;

    if md != 3 && rm == 4 {
        if i >= code.len() {
            return None;
        }
        let sib = code[i];
        i += 1;
        let base = sib & 7;
        if md == 0 && base == 5 {
            i += 4;
        }
    }

    match md {
        0 => {
            if rm == 5 {
                // RIP-relative disp32 cannot be copied verbatim without relocation
                return None;
            }
        }
        1 => i += 1,
        2 => i += 4,
        _ => {}
    }

    (i <= code.len()).then_some(i)
}

/// Computes the exact number of prologue bytes (`>= 14`, `<= 32`) ending on an x86_64
/// instruction boundary with no RIP-relative operands, suitable for `InlineHook::install`.
pub fn calc_stolen_len(code: &[u8]) -> Option<usize> {
    let mut total = 0usize;
    while total < 14 {
        let step = insn_len_no_rip(&code[total..])?;
        total += step;
        if total > 32 {
            return None;
        }
    }
    Some(total)
}

/// Minimum and maximum microphone gain boost in decibels.
pub const MIN_GAIN_DB: i16 = -12;
pub const MAX_GAIN_DB: i16 = 30;

/// Runtime audio settings persisted in `phoenix_stereo.ini`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StereoConfig {
    pub enabled: bool,
    /// Built-in microphone volume boost/cut in dB (-12..=+30, default 0 dB).
    pub gain_db: i16,
    /// Force Constant Bitrate (`OPUS_SET_VBR = 0`).
    pub cbr: bool,
    /// Force CELT-only mode (`OPUS_SET_FORCE_MODE = 1002`).
    pub force_celt: bool,
    /// Hint music signal (`OPUS_SET_SIGNAL = 3002`).
    pub music_signal: bool,
    /// Force 20 kHz fullband (`OPUS_SET_MAX_BANDWIDTH = 1105`, `OPUS_SET_BANDWIDTH = 1105`).
    pub fullband: bool,
    /// Disable Opus DTX so quiet stereo audio doesn't cut out (`OPUS_SET_DTX = 0`).
    pub disable_dtx: bool,
    /// Opus encoder complexity 0..=10 (10 = maximum psychoacoustic precision).
    pub complexity: u8,
    /// PCM input bit-depth hint 8..=24 (24 = full f32 dynamic range).
    pub lsb_depth: u8,
    /// Restore raw stereo PCM if APM/Krisp collapses L/R separation to dual-mono.
    pub apm_stereo_guard: bool,
    /// Log periodic per-frame PCM/Opus diagnostics every ~3s.
    pub verbose_stats: bool,
}

impl Default for StereoConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            gain_db: 0,
            cbr: true,
            force_celt: true,
            music_signal: true,
            fullband: true,
            disable_dtx: true,
            complexity: 10,
            lsb_depth: 24,
            apm_stereo_guard: true,
            verbose_stats: false,
        }
    }
}

impl StereoConfig {
    pub fn to_ini(&self) -> String {
        format!(
            "# Phoenix Stereo for Linux configuration (config format from 99f9/PhoenixStereo)\n\
             # Opus bitrate is fixed at 510000 bps (510 kbps)\n\
             enabled={}\n\
             gain_db={}\n\
             cbr={}\n\
             force_celt={}\n\
             music_signal={}\n\
             fullband={}\n\
             disable_dtx={}\n\
             complexity={}\n\
             lsb_depth={}\n\
             apm_stereo_guard={}\n\
             verbose_stats={}\n",
            self.enabled,
            self.gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB),
            self.cbr,
            self.force_celt,
            self.music_signal,
            self.fullband,
            self.disable_dtx,
            self.complexity,
            self.lsb_depth,
            self.apm_stereo_guard,
            self.verbose_stats,
        )
    }

    pub fn from_ini(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                let as_bool = matches!(val, "1" | "true" | "yes" | "on");
                match key {
                    "enabled" => cfg.enabled = as_bool,
                    "gain_db" => {
                        if let Ok(n) = val.parse::<i16>() {
                            cfg.gain_db = n.clamp(MIN_GAIN_DB, MAX_GAIN_DB);
                        }
                    }
                    "cbr" => cfg.cbr = as_bool,
                    "force_celt" => cfg.force_celt = as_bool,
                    "music_signal" => cfg.music_signal = as_bool,
                    "fullband" => cfg.fullband = as_bool,
                    "disable_dtx" => cfg.disable_dtx = as_bool,
                    "complexity" => {
                        if let Ok(n) = val.parse::<u8>() {
                            cfg.complexity = n.min(10);
                        }
                    }
                    "lsb_depth" => {
                        if let Ok(n) = val.parse::<u8>() {
                            cfg.lsb_depth = n.clamp(8, 24);
                        }
                    }
                    "apm_stereo_guard" => cfg.apm_stereo_guard = as_bool,
                    "verbose_stats" => cfg.verbose_stats = as_bool,
                    _ => {}
                }
            }
        }
        cfg
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prologue_stolen_len_decoder() {
        // 19B prologue: push rbp..rbx (12B) + sub rsp, 0x208 (7B)
        let p19 = [
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
            0x48, 0x81, 0xEC, 0x08, 0x02, 0x00, 0x00, 0x90,
        ];
        assert_eq!(calc_stolen_len(&p19), Some(19));

        // 15B prologue: mov [rsp+0x10], edx (4) + mov r11, rsp (3) + mov [r11+0x18], r8 (4) + mov [r11+0x20], r9 (4)
        let p15 = [
            0x89, 0x54, 0x24, 0x10, 0x4C, 0x8B, 0xDC, 0x4D, 0x89, 0x43, 0x18, 0x4D, 0x89, 0x4B,
            0x20, 0x53,
        ];
        assert_eq!(calc_stolen_len(&p15), Some(15));

        // RIP-relative mov rax, [rip+0x1234] must be rejected
        let rip_rel = [0x48, 0x8B, 0x05, 0x34, 0x12, 0x00, 0x00, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90];
        assert_eq!(calc_stolen_len(&rip_rel), None);

        // 14B Phoenix 2.0 opus_encoder_ctl prologue
        let p14 = [
            0x89, 0x54, 0x24, 0x10, 0x4C, 0x89, 0x44, 0x24, 0x18, 0x4C, 0x89, 0x4C, 0x24, 0x20,
            0x53,
        ];
        assert_eq!(calc_stolen_len(&p14), Some(14));

        // 17B Phoenix 2.0 VoiceProcessingStage::configure prologue
        let p17 = [
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xB0,
            0x01, 0x00, 0x00, 0x90,
        ];
        assert_eq!(calc_stolen_len(&p17), Some(17));
    }
}
