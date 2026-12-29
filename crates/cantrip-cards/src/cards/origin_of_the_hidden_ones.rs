use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::tokens::{self, ASSASSIN_1_1_BLACK_MENACE};
use cantrip_mechanics::{delayed, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 black Assassin creature tokens with menace." (CR 111.1): both under the Saga's controller.
fn create_two_assassins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASSASSIN_1_1_BLACK_MENACE, 2)?;
    Ok(())
}

/// "... create a 1/1 black Assassin creature token with menace that's tapped and attacking." (CR 111.1, 508.4): its controller
/// chooses what it attacks as it enters. It was never declared as an attacker, so it does not trigger "whenever an Assassin
/// attacks" (the ruling). Nothing is targeted, so the trigger has no target to lose.
fn create_tapped_and_attacking_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let assassin = g.card_id(&ASSASSIN_1_1_BLACK_MENACE);
    create_attacking_of_your_choice(g, item.controller, item.object, assassin, 1, true)?;
    Ok(())
}

/// III: sets up the delayed ability, which lasts for the rest of this turn (CR 603.7b).
fn whenever_an_assassin_attacks_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::damage_first_target::<4>, "I \u{2014} This Saga deals 4 damage to any target.").targets(&[targets::ANY]),
        chapter(2, create_two_assassins, "II \u{2014} Create two 1/1 black Assassin creature tokens with menace."),
        chapter(
            3,
            whenever_an_assassin_attacks_this_turn,
            "III \u{2014} Whenever an Assassin you control attacks this turn, create a 1/1 black Assassin creature token with menace that's tapped and attacking.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Assassin) }>),
        create_tapped_and_attacking_assassin,
        "Whenever an Assassin you control attacks this turn, create a 1/1 black Assassin creature token with menace that's tapped and attacking.",
    )],
    ..oracle::ORIGIN_OF_THE_HIDDEN_ONES
};

pub static EXTRA: &[&CardDef] = &[&ASSASSIN_1_1_BLACK_MENACE];
