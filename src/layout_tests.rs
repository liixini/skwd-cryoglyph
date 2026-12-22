const OP_DECORATE: u32 = 71;
const OP_MEMBER_DECORATE: u32 = 72;
const OP_TYPE_POINTER: u32 = 32;
const OP_VARIABLE: u32 = 59;
const DECORATION_ARRAY_STRIDE: u32 = 6;
const DECORATION_OFFSET: u32 = 35;
const STORAGE_PRIVATE: u32 = 6;
const STORAGE_FUNCTION: u32 = 7;
const SPIRV_HEADER_WORDS: usize = 5;
const SPIRV_VERSION: (u8, u8) = (1, 6);
const SHADER: &str = include_str!("shader.wgsl");
const ENTRIES: [(&str, naga::ShaderStage); 2] = [
    ("vs_main", naga::ShaderStage::Vertex),
    ("fs_main", naga::ShaderStage::Fragment),
];

fn layout_variables(words: &[u32]) -> usize {
    let mut laid_out = std::collections::HashSet::new();
    let mut pointers = std::collections::HashMap::new();
    let mut hits = 0;
    let mut at = SPIRV_HEADER_WORDS;
    while at < words.len() {
        let count = (words[at] >> 16) as usize;
        let operands = &words[at + 1..at + count];
        match words[at] & 0xffff {
            OP_DECORATE if operands[1] == DECORATION_ARRAY_STRIDE => {
                let _ = laid_out.insert(operands[0]);
            }
            OP_MEMBER_DECORATE if operands[2] == DECORATION_OFFSET => {
                let _ = laid_out.insert(operands[0]);
            }
            OP_TYPE_POINTER if [STORAGE_PRIVATE, STORAGE_FUNCTION].contains(&operands[1]) => {
                let _ = pointers.insert(operands[0], operands[2]);
            }
            OP_VARIABLE if [STORAGE_PRIVATE, STORAGE_FUNCTION].contains(&operands[2]) => {
                hits += usize::from(
                    pointers
                        .get(&operands[0])
                        .is_some_and(|pointee| laid_out.contains(pointee)),
                );
            }
            _ => {}
        }
        at += count;
    }
    hits
}

#[test]
fn shader_keeps_layout_off_function_and_private_variables() {
    let module = naga::front::wgsl::parse_str(SHADER).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap();
    let options = naga::back::spv::Options {
        lang_version: SPIRV_VERSION,
        force_loop_bounding: true,
        ..Default::default()
    };
    for (entry, stage) in ENTRIES {
        let target = naga::back::spv::PipelineOptions {
            shader_stage: stage,
            entry_point: entry.to_string(),
        };
        let words = naga::back::spv::write_vec(&module, &info, &options, Some(&target)).unwrap();
        assert_eq!(layout_variables(&words), 0, "{entry}");
    }
}
