use cantrip_api::*;
use cantrip_mechanics::combat::{during_combat, no_activating_during_combat};
use cantrip_oracle as oracle;

/// "During combat, players can't cast instant spells" (CR 101.2, 601.3): every player, judged as the spell is cast.
fn no_instants_during_combat(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !(during_combat(q) && q.chars(spell).is(CardType::Instant))
}

pub static CARD: CardDef = CardDef {
    spell_rules: &[no_instants_during_combat],
    activation_rules: &[no_activating_during_combat],
    ..oracle::HAND_TO_HAND
};
