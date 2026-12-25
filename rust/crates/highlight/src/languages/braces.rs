//! Languages in the family of C: braces, semicolons and `//`.

use super::*;

pub const LANGUAGES: &[Language] = &[
    Language {
        label: "Swift",
        names: &["swift"],
        quotes: &[TRIPLE_DOUBLE, DOUBLE],
        keywords: "actor as async await break case catch class continue default defer deinit do else enum extension fallthrough fileprivate final for func guard if import in init inout internal is lazy let mutating nonisolated open override private protocol public repeat required rethrows return self Self sending some any static struct subscript super switch throw throws try typealias unowned var weak where while yield",
        types: "Int Double Float Bool String Character Array Dictionary Set URL Data Date UUID Void Never Error Task Result Optional",
        literals: "true false nil",
        ..C_LIKE
    },
    Language {
        label: "JavaScript",
        names: &["javascript", "js", "jsx", "mjs", "cjs"],
        quotes: &[DOUBLE, SINGLE, TEMPLATE],
        keywords: JAVASCRIPT,
        types: "Array Boolean Date Error Function Map Math Number Object Promise Proxy RegExp Set String Symbol WeakMap WeakSet",
        literals: "true false null undefined NaN Infinity",
        has_patterns: true,
        ..C_LIKE
    },
    Language {
        label: "TypeScript",
        names: &["typescript", "ts", "tsx", "mts", "cts"],
        quotes: &[DOUBLE, SINGLE, TEMPLATE],
        keywords: JAVASCRIPT,
        types: "string number boolean object unknown never any bigint symbol Promise Array Record Partial Readonly Map Set Date Error",
        literals: "true false null undefined NaN Infinity",
        has_patterns: true,
        ..C_LIKE
    },
    Language {
        label: "Rust",
        names: &["rust", "rs"],
        quotes: &[
            Quote { open: "r##\"", close: "\"##", escapes: false, spans_lines: true },
            Quote { open: "r#\"", close: "\"#", escapes: false, spans_lines: true },
            Quote { open: "r\"", close: "\"", escapes: false, spans_lines: true },
            Quote { spans_lines: true, ..DOUBLE },
        ],
        has_single_letters: true,
        keywords: "as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type union unsafe use where while yield",
        types: "bool char str String Vec Option Result Box Rc Arc Cell RefCell HashMap HashSet BTreeMap BTreeSet Cow i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64",
        literals: "true false Some None Ok Err",
        ..C_LIKE
    },
    Language {
        label: "Go",
        names: &["go", "golang"],
        quotes: &[DOUBLE, SINGLE, RAW_BACKTICKS],
        keywords: "break case chan const continue default defer else fallthrough for func go goto if import interface map package range return select struct switch type var",
        types: "bool byte rune string int int8 int16 int32 int64 uint uint8 uint16 uint32 uint64 uintptr float32 float64 complex64 complex128 error any",
        literals: "true false nil iota",
        uses_tabs: true,
        ..C_LIKE
    },
    Language {
        label: "C",
        names: &["c", "h", "cl"],
        keywords: "alignas alignof auto break case const constexpr continue default do else enum extern for goto if inline register restrict return sizeof static static_assert struct switch thread_local typedef typeof union volatile while",
        types: C_TYPES,
        literals: "true false NULL nullptr",
        ..C_LIKE
    },
    Language {
        label: "C++",
        names: &["cpp", "c++", "cc", "cxx", "hpp", "hh", "hxx", "h++", "ipp", "inl", "ino", "tpp", "cu", "cuh"],
        quotes: &[Quote { open: "R\"(", close: ")\"", escapes: false, spans_lines: true }, DOUBLE, SINGLE],
        keywords: "alignas alignof and asm auto break case catch class co_await co_return co_yield concept const const_cast consteval constexpr constinit continue decltype default delete do dynamic_cast else enum explicit export extern final for friend goto if import inline module mutable namespace new noexcept not operator or override private protected public register reinterpret_cast requires return sizeof static static_assert static_cast struct switch template this thread_local throw try typedef typeid typename union using virtual volatile while xor",
        types: C_TYPES,
        literals: "true false NULL nullptr",
        ..C_LIKE
    },
    Language {
        label: "Objective-C",
        names: &["objc", "objective-c", "m", "mm"],
        keywords: "auto break case const continue default do else enum extern for goto if in inline return self sizeof static struct super switch typedef union volatile while",
        types: C_TYPES,
        literals: "YES NO true false nil Nil NULL",
        ..C_LIKE
    },
    Language {
        label: "C#",
        names: &["csharp", "c#", "cs", "csx"],
        quotes: &[
            TRIPLE_DOUBLE,
            Quote { open: "$@\"", close: "\"", escapes: false, spans_lines: true },
            Quote { open: "@\"", close: "\"", escapes: false, spans_lines: true },
            DOUBLE,
            SINGLE,
        ],
        keywords: "abstract as async await base break case catch checked class const continue default delegate do else enum event explicit extern finally fixed for foreach get goto if implicit in init interface internal is lock nameof namespace new not operator or and out override params partial private protected public readonly record ref required return sealed set sizeof stackalloc static struct switch this throw try typeof unchecked unsafe using value var virtual volatile when where while with yield",
        types: "bool byte sbyte char decimal double float int uint nint nuint long ulong object short ushort string void dynamic",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "Java",
        names: &["java", "jsh"],
        quotes: &[TRIPLE_DOUBLE, DOUBLE, SINGLE],
        keywords: "abstract assert break case catch class const continue default do else enum extends final finally for goto if implements import instanceof interface native new non-sealed package permits private protected public record return sealed static strictfp super switch synchronized this throw throws transient try var volatile when while yield",
        types: "boolean byte char double float int long short void String Object Integer Double Boolean List Map Set",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "Kotlin",
        names: &["kotlin", "kt", "kts"],
        quotes: &[TRIPLE_DOUBLE, DOUBLE, SINGLE],
        keywords: "abstract actual annotation as break by catch class companion const constructor continue crossinline data do else enum expect external final finally for fun if import in infix init inline inner interface internal is lateinit noinline object open operator out override package private protected public reified return sealed super suspend tailrec this throw try typealias val var vararg when where while",
        types: "Any Array Boolean Byte Char Double Float Int List Long Map Nothing Set Short String Unit",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "Scala",
        names: &["scala", "sc", "sbt"],
        quotes: &[TRIPLE_DOUBLE, DOUBLE],
        has_single_letters: true,
        keywords: "abstract case catch class def do else enum export extends extension final finally for forSome given if implicit import inline lazy match new object opaque override package private protected return sealed super then this throw trait try type using val var while with yield",
        types: "Any AnyRef AnyVal Array Boolean Byte Char Double Float Int List Long Map Nothing Option Seq Set Short String Unit Vector",
        literals: "true false null None Some",
        opens: &["=>", "=", "then", "do", "else", ":"],
        ..C_LIKE
    },
    Language {
        label: "Groovy",
        names: &["groovy", "gradle", "gvy", "jenkinsfile"],
        quotes: &[TRIPLE_DOUBLE, TRIPLE_SINGLE, DOUBLE, SINGLE],
        keywords: "abstract as assert break case catch class const continue def default do else enum extends final finally for goto if implements import in instanceof interface native new package private protected public return static super switch synchronized this throw throws trait transient try var void volatile while",
        types: "boolean byte char double float int long short String Object List Map",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "Dart",
        names: &["dart"],
        quotes: &[TRIPLE_DOUBLE, TRIPLE_SINGLE, DOUBLE, SINGLE],
        keywords: "abstract as assert async await base break case catch class const continue covariant default deferred do else enum export extends extension external factory final finally for get hide if implements import in interface is late library mixin new of on operator part required rethrow return sealed set show static super switch sync this throw try typedef var when while with yield",
        types: "bool double dynamic Function Future int Iterable List Map Never num Object Set Stream String void",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "PHP",
        names: &["php", "php5", "phtml", "phps"],
        kind: Kind::Php,
        line_comments: &["//", "#"],
        quotes: &[TEXT, RAW_TEXT],
        variables: "$",
        keywords: "abstract and array as break callable case catch class clone const continue declare default do echo else elseif empty enddeclare endfor endforeach endif endswitch endwhile enum extends final finally fn for foreach function global goto if implements include include_once instanceof insteadof interface isset list match namespace new or print private protected public readonly require require_once return static switch throw trait try unset use while xor yield",
        types: "bool float int iterable mixed never object string void self parent",
        literals: "true false null TRUE FALSE NULL",
        ..C_LIKE
    },
    Language {
        label: "Zig",
        names: &["zig", "zon"],
        block_comments: &[],
        keywords: "addrspace align allowzero and anyframe anytype asm async await break callconv catch comptime const continue defer else enum errdefer error export extern fn for if inline linksection noalias noinline nosuspend opaque or orelse packed pub resume return struct suspend switch test threadlocal try union unreachable usingnamespace var volatile while",
        types: "anyerror bool f16 f32 f64 f128 i8 i16 i32 i64 i128 isize noreturn type u8 u16 u32 u64 u128 usize void",
        literals: "true false null undefined",
        ..C_LIKE
    },
    Language {
        label: "D",
        names: &["d", "di"],
        quotes: &[DOUBLE, SINGLE, RAW_BACKTICKS],
        keywords: "abstract alias align asm assert auto body break case cast catch class const continue debug default delegate deprecated do else enum export extern final finally for foreach function goto if immutable import in inout interface invariant is lazy mixin module new nothrow out override package pragma private protected public pure ref return scope shared static struct super switch synchronized template this throw try typeid typeof union unittest version while with",
        types: "bool byte char dchar double float int long real short string ubyte uint ulong ushort void wchar",
        literals: "true false null",
        ..C_LIKE
    },
    Language {
        label: "V",
        names: &["vlang", "vsh"],
        quotes: &[DOUBLE, SINGLE, BACKTICK],
        keywords: "as asm assert atomic break const continue defer else enum fn for global go goto if import in interface is lock match module mut or pub return rlock select shared spawn static struct type union unsafe",
        types: "bool byte f32 f64 i8 i16 i64 int rune string u8 u16 u32 u64 voidptr",
        literals: "true false none nil",
        uses_tabs: true,
        ..C_LIKE
    },
    Language {
        label: "Odin",
        names: &["odin"],
        quotes: &[DOUBLE, SINGLE, RAW_BACKTICKS],
        keywords: "asm auto_cast bit_set break case cast context continue defer distinct do dynamic else enum fallthrough for foreign if import in map matrix not_in or_else or_return package proc return struct switch transmute typeid union using when where",
        types: "bool byte f16 f32 f64 i8 i16 i32 i64 int rawptr rune string u8 u16 u32 u64 uint uintptr",
        literals: "true false nil",
        uses_tabs: true,
        ..C_LIKE
    },
    Language {
        label: "Solidity",
        names: &["solidity", "sol"],
        keywords: "abstract anonymous as assembly break calldata case catch constant constructor continue contract default delete do else emit enum error event external fallback for function if immutable import indexed interface internal is library mapping memory modifier new override payable pragma private public pure receive return returns revert storage struct switch try type unchecked using view virtual while",
        types: "address bool bytes bytes32 int int256 string uint uint8 uint256",
        literals: "true false wei gwei ether seconds minutes hours days weeks",
        ..C_LIKE
    },
    Language {
        label: "Shader",
        names: &[
            "glsl", "hlsl", "wgsl", "vert", "frag", "geom", "comp", "tesc", "tese", "shader", "metal", "fx", "cginc",
        ],
        keywords: "attribute break buffer case const constant continue default device discard do else flat fn for fragment highp if in inout kernel layout let loop lowp mediump out override packed return shared smooth static struct switch texture uniform using var varying vertex while workgroup",
        types: "bool bvec2 bvec3 bvec4 double f16 f32 float float2 float3 float4 float4x4 half half2 half3 half4 i32 int int2 int3 int4 ivec2 ivec3 ivec4 mat2 mat3 mat4 sampler sampler2D samplerCube u32 uint uvec2 uvec3 uvec4 vec2 vec3 vec4 void",
        literals: "true false",
        ..C_LIKE
    },
    Language {
        label: "Protocol Buffers",
        names: &["protobuf", "proto"],
        keywords: "enum extend extensions import message oneof option optional package public repeated required reserved returns rpc service stream syntax to weak",
        types: "bool bytes double fixed32 fixed64 float int32 int64 map sfixed32 sfixed64 sint32 sint64 string uint32 uint64",
        literals: "true false",
        ..C_LIKE
    },
    Language {
        label: "QML",
        names: &["qml"],
        quotes: &[DOUBLE, SINGLE, TEMPLATE],
        keywords: "alias as async await break case catch class component const continue default delete do else enum finally for function if import in instanceof let new on pragma property readonly required return signal switch this throw try typeof var while with",
        types: "bool color date double int list real string url variant",
        literals: "true false null undefined",
        ..C_LIKE
    },
    Language {
        label: "Verilog",
        names: &["verilog", "v", "vh", "systemverilog", "sv", "svh"],
        quotes: &[DOUBLE],
        keywords: "always always_comb always_ff always_latch and assign automatic begin break buf case casex casez class const continue default defparam disable do edge else end endcase endclass endfunction endgenerate endinterface endmodule endpackage endtask enum extends final for forever fork function generate genvar if import initial inout input interface join localparam modport module nand negedge nor not or output package packed parameter posedge repeat return signed specify struct task typedef unique unsigned virtual void wait while xnor xor",
        types: "bit byte event int integer logic longint real reg shortint string supply0 supply1 time tri wire",
        literals: "",
        opens: &["begin"],
        ..C_LIKE
    },
];

const JAVASCRIPT: &str = "abstract as asserts async await break case catch class const continue debugger declare default delete do else enum export extends finally for from function get if implements import in infer instanceof interface is keyof let namespace new of override package private protected public readonly return satisfies set static super switch this throw try type typeof using var void while with yield";

const C_TYPES: &str = "bool char char8_t char16_t char32_t double float int int8_t int16_t int32_t int64_t intptr_t long ptrdiff_t short signed size_t ssize_t uint8_t uint16_t uint32_t uint64_t uintptr_t unsigned void wchar_t string vector map set unordered_map unique_ptr shared_ptr optional pair FILE id BOOL NSInteger NSString NSArray NSObject instancetype";
