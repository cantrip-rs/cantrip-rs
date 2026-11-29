use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If you control a commander" (CR 903.3d): a permanent on the battlefield that is a commander, under the caster's
/// control - whoever owns it (the ruling: "it doesn't matter whose commander you control"). A commander in the command zone
/// is not controlled, a copy of one is no commander (CR 707.2), and a merged permanent with a commander among its
/// components is one (CR 903.3c), as `Obj::commander` keeps it. Asked as the spell is announced (CR 601.2b).
fn controls_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 601.2b): an alternative
/// cost naming no zone. "Creatures you control gain indestructible until end of turn." (CR 702.12b, 611.2c): the creatures
/// the caster controls as it resolves, and none that enters later.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost")
        .condition(controls_a_commander)],
    ..oracle::FLAWLESS_MANEUVER
};
