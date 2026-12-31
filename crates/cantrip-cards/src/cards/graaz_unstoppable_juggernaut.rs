use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{also_a, base_pt, other_creatures_you_control};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str =
    "Other creatures you control have base power and toughness 5/3 and are Juggernauts in addition to their other creature types.";

/// Whether `creature` is one of the "Juggernauts you control" of `source`, the type a word of its text (CR 612.2).
fn is_your_juggernaut(q: &dyn Query, source: ObjectId, creature: ObjectId) -> bool {
    q.controller(creature) == q.controller(source) && q.chars(creature).has_subtype(q.words(source).subtype(Subtype::Juggernaut))
}

/// "Juggernauts you control attack each combat if able." (CR 508.1d): Graaz's rule and no ability the creatures have (CR 613.11), so
/// one that has lost its abilities must attack too.
fn your_juggernauts_attack(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    is_your_juggernaut(q, asker.source, creature)
}

/// "Juggernauts you control can't be blocked by Walls." (CR 509.1b), both types words of the text (CR 612.2).
fn walls_cant_block_your_juggernauts(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    !is_your_juggernaut(q, source, attacker) || !q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Wall))
}

/// The last ability is one effect in layers 4 and 7b (CR 613.1d, 613.4b, 613.6); counters and other modifications apply to the 5/3.
pub static CARD: CardDef = CardDef {
    attack_requirements: &[your_juggernauts_attack],
    block_rules: &[walls_cant_block_your_juggernauts],
    statics: &[
        static_ability(Layer::Type, other_creatures_you_control, also_a::<{ lands::sub(Subtype::Juggernaut) }>, STATIC_TEXT),
        static_ability(Layer::PtSet, other_creatures_you_control, base_pt::<5, 3>, STATIC_TEXT).continues(),
    ],
    ..oracle::GRAAZ_UNSTOPPABLE_JUGGERNAUT
};
