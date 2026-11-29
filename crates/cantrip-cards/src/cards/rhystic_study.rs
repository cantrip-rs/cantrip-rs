use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may draw a card unless that player pays {1}" (CR 118.12a, 121.3): the spell's caster chooses first, as the ability
/// resolves, before the spell does (the rulings).
fn draw_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw_a_card_unless_that_player_pays(g, item, cost("{1}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        draw_unless_paid,
        "Whenever an opponent casts a spell, you may draw a card unless that player pays {1}.",
    )],
    ..oracle::RHYSTIC_STUDY
};
