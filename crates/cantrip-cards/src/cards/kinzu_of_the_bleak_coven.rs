use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayAndExileToCopy", "pay {cost} and exile {subject}?", "You create a token that's a copy of it, except it's 1/1 and has toxic 1", "Pay {cost} and exile it", "Don't");

/// "Has toxic 1" as the copy's exception (CR 707.9a, 702.164b), added to any toxic the copied creature has. Not a card anyone plays: a
/// definition for it to be referred to by.
pub static EXCEPTION: CardDef = CardDef { name: "Kinzu of the Bleak Coven (copy exception)", text: "Toxic 1", toxic: 1, ..CardDef::BLANK };

/// "You may pay 2 life and exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and has toxic 1." (CR
/// 118.12, 608.2d, 608.2h): both or neither, so nothing is asked once the card has left the graveyard. The copy is of the creature as it
/// last was on the battlefield.
fn pay_and_exile_it_for_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let died = g.found_all_after_move(creature);
    if died.is_empty() || !g.may_pay(g.item_asker(item, item.controller), creature, life(2), &PAY)? {
        return Ok(());
    }
    g.exile_all(&died);
    let values = g.copiable_values(creature).sized(1, 1).with_text(g.card_id(&EXCEPTION));
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        pay_and_exile_it_for_a_copy,
        "Whenever another nontoken creature you control dies, you may pay 2 life and exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and has toxic 1. (Players dealt combat damage by it also get a poison counter.)",
    )],
    ..oracle::KINZU_OF_THE_BLEAK_COVEN
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
