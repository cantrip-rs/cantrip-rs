use cantrip_api::*;
use cantrip_mechanics::statics::opponents_cant_cast_spells_during_your_turn;
use cantrip_oracle as oracle;

/// "Any player may cast spells as though they had flash" (CR 702.8a, 601.3b): a flash rule that names no caster and no kind of
/// spell, so every player's spells, from any zone they are cast from, have flash for every player.
fn any_spell_has_flash(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

/// "Your opponents can't cast spells during your turn" (CR 101.2): the shared cast rule (`opponents_cant_cast_spells_during_your_turn`).
pub static CARD: CardDef = CardDef {
    flash_rules: &[any_spell_has_flash],
    cast_rules: &[opponents_cant_cast_spells_during_your_turn],
    ..oracle::TIDAL_BARRACUDA
};
