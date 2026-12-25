//! The kinds of diagrams.

/// Those that this crate can read. All others are drawn as well, but not checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Flowchart,
    Sequence,
    Class,
    State,
    Entities,
    Gantt,
    Pie,
    Mindmap,
    Timeline,
    Git,
    Journey,
    Quadrant,
    Chart,
    Other,
}

/// How a diagram can begin, in the order in which people need them.
const WORDS: [(&str, Kind); 47] = [
    ("flowchart", Kind::Flowchart),
    ("graph", Kind::Flowchart),
    ("sequenceDiagram", Kind::Sequence),
    ("classDiagram", Kind::Class),
    ("classDiagram-v2", Kind::Class),
    ("stateDiagram-v2", Kind::State),
    ("stateDiagram", Kind::State),
    ("erDiagram", Kind::Entities),
    ("gantt", Kind::Gantt),
    ("pie", Kind::Pie),
    ("mindmap", Kind::Mindmap),
    ("timeline", Kind::Timeline),
    ("gitGraph", Kind::Git),
    ("journey", Kind::Journey),
    ("quadrantChart", Kind::Quadrant),
    ("xychart", Kind::Chart),
    ("xychart-beta", Kind::Chart),
    ("flowchart-elk", Kind::Flowchart),
    ("swimlane", Kind::Other),
    ("requirementDiagram", Kind::Other),
    ("requirement", Kind::Other),
    ("C4Context", Kind::Other),
    ("C4Container", Kind::Other),
    ("C4Component", Kind::Other),
    ("C4Dynamic", Kind::Other),
    ("C4Deployment", Kind::Other),
    ("sankey", Kind::Other),
    ("sankey-beta", Kind::Other),
    ("block", Kind::Other),
    ("block-beta", Kind::Other),
    ("packet", Kind::Other),
    ("packet-beta", Kind::Other),
    ("architecture", Kind::Other),
    ("architecture-beta", Kind::Other),
    ("kanban", Kind::Other),
    ("radar", Kind::Other),
    ("radar-beta", Kind::Other),
    ("treemap", Kind::Other),
    ("treemap-beta", Kind::Other),
    ("venn", Kind::Other),
    ("venn-beta", Kind::Other),
    ("ishikawa", Kind::Other),
    ("treeView", Kind::Other),
    ("wardley", Kind::Other),
    ("cynefin", Kind::Other),
    ("usecase", Kind::Other),
    ("info", Kind::Other),
];

impl Kind {
    /// What a word at the start of a diagram stands for.
    pub fn of(word: &str) -> Option<Self> {
        WORDS.iter().find(|(known, _)| *known == word).map(|(_, kind)| *kind)
    }

    pub(crate) fn words() -> impl Iterator<Item = &'static str> {
        WORDS.iter().map(|(word, _)| *word)
    }
}
