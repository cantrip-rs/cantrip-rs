use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "PutFishedCardOntoBattlefield",
    "put the exiled permanent card onto the battlefield under your control?",
    "If you don't, you create a 1/1 blue Fish creature token",
    "Put it onto the battlefield",
    "Leave it exiled",
);

/// "Exile the top card of that player's library. If it's a permanent card, you may put it onto the battlefield under your
/// control. If you don't, create a 1/1 blue Fish creature token." (CR 406.3, 608.2d, 110.2a, 110.4a): "if you don't" asks
/// only whether you chose to put it (CR 118.12), so declining a permanent card (the ruling), a card that isn't one or can't enter,
/// and an empty library all make the Fish.
fn fish_for_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    let exiled = g.exile_all(&top).first().copied();
    g.end_sentence();
    let you = item.controller;
    if let Some(card) = exiled {
        if g.obj(card).zone.is(ZoneKind::Exile)
            && targets::is_permanent_card(&g.chars(card))
            && effects::ask_may_enter(g, you, item.object, &[(card, you)], Purpose::Ask(&ASK))?
        {
            g.put_onto_battlefield(card, you, false)?;
            return Ok(());
        }
    }
    tokens::create_a_fish(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            fish_for_a_permanent,
            "Whenever equipped creature deals combat damage to a player, exile the top card of that player's library. If it's a permanent card, you may put it onto the battlefield under your control. If you don't, create a 1/1 blue Fish creature token.",
        ),
        attach::equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::FISHING_GEAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::FISH];
