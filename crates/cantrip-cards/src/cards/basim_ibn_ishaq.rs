use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw a card. Basim Ibn Ishaq can't be blocked this turn." (CR 121.1, 509.1b): the second is an effect on him as this
/// resolves, so a Basim that has left gets nothing.
fn draw_and_hide(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    effects::this_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
            draw_and_hide,
            "Whenever you cast a historic spell, draw a card. Basim Ibn Ishaq can't be blocked this turn. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::plus_one_counter_on_this,
            "Whenever Basim Ibn Ishaq deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::BASIM_IBN_ISHAQ
};
