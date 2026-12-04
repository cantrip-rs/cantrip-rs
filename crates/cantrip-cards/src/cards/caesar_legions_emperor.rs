use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::tokens::SOLDIER_RED_WHITE_HASTE;
use cantrip_mechanics::triggers::YOU_ATTACK;
use cantrip_mechanics::{damage_target, effects, select, targets};
use cantrip_oracle as oracle;

/// "Whenever you attack, you may sacrifice another creature. When you do, choose two -" (CR 701.21a, 603.12): the creature is
/// chosen as the ability resolves, not as a cost, and declining is the empty answer to an up-to-one choice. The reflexive ability
/// triggers only for a creature actually sacrificed, its modes and target chosen as it goes on the stack (the ruling, CR 700.2b).
fn may_sacrifice_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, select::another_creature_permanents(select::up_to(1)))
}

/// "Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking." (CR 111.1, 508.4): their
/// controller chooses what each one attacks as it enters; they were never declared as attackers, so nothing that triggers
/// "whenever you attack" sees them (the ruling).
fn soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.card_id(&SOLDIER_RED_WHITE_HASTE);
    create_attacking_of_your_choice(g, item.controller, item.object, soldier, 2, true)?;
    Ok(())
}

/// "Caesar deals damage equal to the number of creature tokens you control to target opponent." (CR 120.3, 608.2h): the tokens
/// are counted as this mode resolves, after the Soldiers of the first mode if it was chosen too (CR 608.2c: the modes are done
/// in the order written); a token that is no longer a creature is not counted. Caesar deals it as he last existed if he has
/// left (CR 113.7a).
fn damage_by_creature_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let state = g.state();
    let tokens = state.battlefield().iter().filter(|&&id| state.obj(id).token && g.controller(id) == you && g.chars(id).is(CardType::Creature)).count();
    damage_target(g, item, 0, tokens as u32);
    Ok(())
}

/// "Choose two" (CR 700.2), chosen as the reflexive ability goes on the stack (CR 603.3c, 700.2b).
static MODAL: ModalDef = modes(&[
    mode(soldiers, "Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking."),
    mode(effects::draw_a_card_and_lose_1_life, "You draw a card and you lose 1 life."),
    mode(damage_by_creature_tokens, "Caesar deals damage equal to the number of creature tokens you control to target opponent.")
        .targets(&[targets::OPPONENT]),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_ATTACK,
        may_sacrifice_another_creature,
        "Whenever you attack, you may sacrifice another creature. When you do, choose two \u{2014}\n\u{2022} Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking.\n\u{2022} You draw a card and you lose 1 life.\n\u{2022} Caesar deals damage equal to the number of creature tokens you control to target opponent.",
    )],
    delayed: &[modal_delayed_trigger(
        &MODAL,
        "When you do, choose two \u{2014}\n\u{2022} Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking.\n\u{2022} You draw a card and you lose 1 life.\n\u{2022} Caesar deals damage equal to the number of creature tokens you control to target opponent.",
    )],
    ..oracle::CAESAR_LEGIONS_EMPEROR
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER_RED_WHITE_HASTE];
