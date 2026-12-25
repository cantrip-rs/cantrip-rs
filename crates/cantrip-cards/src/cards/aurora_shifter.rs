use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question =
    Question::new("PayEnergyCost", "pay two energy?", "When you do, this creature becomes a copy of another target creature you control", "Pay 2 energy", "Don't pay").amount(2);

/// "You get that many {E}": as much energy as the damage it dealt.
fn get_that_much_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, item.matched_damage_amount() as i32);
    Ok(())
}

/// "You may pay {E}{E}. When you do, ..." (CR 118.12, 603.12): a player without both is not asked, and the copy is a reflexive
/// ability whose target is chosen once the energy is paid.
fn may_pay_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.state().player(you).energy() < 2 || !effects::ask_may(g, you, item.object, Purpose::Ask(&PAY))? {
        return Ok(());
    }
    g.change_energy(you, -2);
    let this = g.card_id(&CARD);
    g.reflexive_trigger(item.object, you, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

/// "This creature becomes a copy of another target creature you control, except it has this ability and 'Whenever this creature
/// deals combat damage to a player, you get that many {E}'" (CR 707.9a): this card's two abilities, for good.
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let exception = |copied: Copiable| copied.with_ability(AbilityRef { card, index: 1 }).with_ability(AbilityRef { card, index: 0 });
    copy::this_becomes_a_copy_of_target(g, item, exception, Duration::Indefinite)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            get_that_much_energy,
            "Whenever this creature deals combat damage to a player, you get that many {E}.",
        )
        .damage_amount(),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            may_pay_two_energy,
            "At the beginning of combat on your turn, you may pay {E}{E}. When you do, this creature becomes a copy of another target creature you control, except it has this ability and \"Whenever this creature deals combat damage to a player, you get that many {E}.\"",
        ),
    ],
    delayed: &[delayed_trigger(
        become_a_copy,
        "When you do, this creature becomes a copy of another target creature you control, except it has this ability and \"Whenever this creature deals combat damage to a player, you get that many {E}.\"",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::AURORA_SHIFTER
};
