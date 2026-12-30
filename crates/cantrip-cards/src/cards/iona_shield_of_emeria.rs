use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells of the chosen color" (CR 101.2, 601.3). With no color chosen nothing is barred
/// (CR 607.5a).
fn opponents_cant_cast_spells_of_chosen_color(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    if player == asker.controller {
        return true;
    }
    match q.state().chosen_color(q.linked_to(asker)) {
        Some(color) => !q.chars(spell).colors.has(color),
        None => true,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    spell_rules: &[opponents_cant_cast_spells_of_chosen_color],
    ..oracle::IONA_SHIELD_OF_EMERIA
};
