use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 903.3d): a commander
/// permanent on the battlefield under the caster's control, whoever's commander it is (the 2020-04-17 ruling), as the spell
/// is announced (CR 601.2b). A commander in the command
/// zone is not controlled, and a permanent copying one is no commander (CR 903.3); `permanents_of` is the battlefield alone.
fn controls_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "You may choose new targets for target spell or ability." (CR 115.7d-f): its controller may leave any of the targets as
/// they are, even illegal ones, or change them to legal ones, only the final set being judged; a division stays as it was.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.choose_new_targets(item.target(0), item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_ABILITY], effect),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(controls_a_commander)],
    ..oracle::DEFLECTING_SWAT
};
