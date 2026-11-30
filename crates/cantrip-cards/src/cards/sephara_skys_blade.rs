use cantrip_api::*;
use cantrip_mechanics::{statics, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Untapped creatures you control with flying", as the permanents the alternative cost taps (CR 118.3): flying read as the
/// layers make it now, and a creature that came under your control this turn counts (CR 302.6 limits only a creature's own
/// {T} abilities; the card's ruling of 2019-07-12).
fn untapped_flier_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).keywords.has(Keyword::Flying)
}

/// "Other creatures you control with flying" (CR 613.1f, layer 6): flying as the entries applied so far leave the creature,
/// so a creature given flying in layer 6 is given indestructible after it (CR 613.8a dependency) and one that loses flying
/// is not; Sephara's own flying never makes itself indestructible.
fn other_fliers_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && so_far.keywords.has(Keyword::Flying)
}

/// Flying and lifelink are core keywords read from its characteristics.
pub static CARD: CardDef = CardDef {
    // "You may pay {W} and tap four untapped creatures you control with flying rather than pay this spell's mana cost" (CR
    // 118.9): an alternative cost, so cost increases still apply to it and the mana value is unchanged (CR 118.9c-d).
    ways: &[way(
        cost("{W}").and(tap_untapped(4, untapped_flier_you_control)),
        ZoneKind::Hand,
        "Pay {W} and tap four untapped creatures you control with flying",
    )],
    statics: &[static_ability(
        Layer::Ability,
        other_fliers_you_control,
        statics::have_indestructible,
        "Other creatures you control with flying have indestructible.",
    )],
    ..oracle::SEPHARA_SKYS_BLADE
};
