use cantrip_api::*;
use cantrip_mechanics::tokens::{self, CITIZEN};
use cantrip_mechanics::triggers::{EACH_PLAYERS_BEGINNING_OF_COMBAT, THIS_ENTERS};
use cantrip_mechanics::{card_types, effects, goad, pump, targets, untapped_you_control};
use cantrip_oracle as oracle;

const TAP_TWO: Question = Question::new(
    "TapPermanent",
    "tap two untapped creatures you control to give a creature that player controls +2/+2 and trample, and goad it?",
    "",
    "Tap two",
    "Don't tap",
);

/// "When Kitt Kanto enters, create a 1/1 green and white Citizen creature token." (CR 111.4)
fn citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CITIZEN, 1)?;
    Ok(())
}

/// "At the beginning of combat on each player's turn, you may tap two untapped creatures you control. When you do, ..." (CR 118.12,
/// 603.12): the reflexive ability is put on the stack about the turn's player (`Target::Player`), so its target is one of their creatures.
fn may_tap_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let active = g.state().turn.active;
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Creature]) }>), &TAP_TWO)? {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Player(active));
    }
    Ok(())
}

/// "When you do, target creature that player controls gets +2/+2 and gains trample until end of turn. Goad that creature." (CR 701.15a):
/// the controller of Kitt goads it until their next turn; with no target the reflexive trigger is removed from the stack.
fn pump_trample_and_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 2);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    });
    g.end_sentence();
    goad::goad(g, item, creature);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&CITIZEN];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, citizen, "When Kitt Kanto enters, create a 1/1 green and white Citizen creature token."),
        triggered(
            EACH_PLAYERS_BEGINNING_OF_COMBAT,
            may_tap_two,
            "At the beginning of combat on each player's turn, you may tap two untapped creatures you control. When you do, target creature that player controls gets +2/+2 and gains trample until end of turn. Goad that creature.",
        ),
    ],
    delayed: &[delayed_trigger(pump_trample_and_goad, "When you do, target creature that player controls gets +2/+2 and gains trample until end of turn. Goad that creature.")
        .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::KITT_KANTO_MAYHEM_DIVA
};
