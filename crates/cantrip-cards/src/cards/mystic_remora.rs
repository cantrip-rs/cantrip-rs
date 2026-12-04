use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

/// "You may draw a card unless that player pays {4}" (CR 118.12a, 121.3).
fn draw_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw_a_card_unless_that_player_pays(g, item, cost("{4}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(Payment::Mana(mana("{1}")), "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"),
        triggered(when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell), draw_unless_paid,
            "Whenever an opponent casts a noncreature spell, you may draw a card unless that player pays {4}."),
    ],
    ..oracle::MYSTIC_REMORA
};
