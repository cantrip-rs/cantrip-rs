use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player mills cards equal to its power." (CR 701.17a, 608.2h): Neerdiv's power as this resolves, or as it last existed
/// (the ruling); none for a power of zero or less.
fn mill_cards_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    g.mill(player, power);
    Ok(())
}

/// "Whenever you cast a spell from your graveyard or activate an ability of a card in your graveyard" (CR 601.2a, 602.2, 603.2): a
/// spell you cast from your graveyard, or any ability you activate that works from a graveyard, a mana ability too, of a card
/// of yours. It triggers as the spell or ability is put on the stack, so it resolves first (the ruling).
fn you_use_a_card_in_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Some(fired) = triggers::you_cast_a_spell_from_your_graveyard(q, me, event) {
        return Some(fired);
    }
    let (card, player, def) = triggers::activation(q, event)?;
    if player == me.controller && def.from == ZoneKind::Graveyard && q.obj(card).owner == me.controller { Fired::PLAIN } else { None }
}

/// "Draw a card and put a +1/+1 counter on Neerdiv."
fn draw_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_BECOMES_TAPPED, mill_cards_equal_to_its_power, "Whenever Neerdiv becomes tapped, target player mills cards equal to its power.")
            .targets(&[targets::PLAYER]),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), you_use_a_card_in_your_graveyard),
            draw_and_grow,
            "Whenever you cast a spell from your graveyard or activate an ability of a card in your graveyard, draw a card and put a +1/+1 counter on Neerdiv.",
        ),
    ],
    ..oracle::NEERDIV_DEVIOUS_DIVER
};
