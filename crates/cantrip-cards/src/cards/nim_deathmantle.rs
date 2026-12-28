use cantrip_api::*;
use cantrip_mechanics::{attach, lands, statics, triggers};
use cantrip_oracle as oracle;

const RETURN: Question = Question::new("ReturnWithDeathmantle", "pay {cost} to return {subject} to the battlefield?", "Nim Deathmantle is attached to it", "Pay {cost}", "Don't pay");

const EQUIPPED: &str = "Equipped creature gets +2/+2, has intimidate, and is a black Zombie.";

/// "Is a black ..." (CR 105.3, 613.1e, layer 5): black and no other color (the ruling), black a word of this card's text (CR 612.2).
fn black(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = view.words(source).colors(ColorSet::of(Color::Black));
}

/// "You may pay {4}. If you do, return that card to the battlefield and attach this Equipment to it" (CR 118.12, 400.7e): the
/// payment is asked even if the card has left the graveyard, and then returns nothing (the ruling). The card, each card of a
/// merged permanent (CR 731.3c), enters under the ability's controller's control (CR 110.2a); an Equipment that can't be attached
/// to it stays where it is (CR 701.3b, the ruling).
fn pay_to_return_and_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), creature, cost("{4}"), &RETURN)? {
        return Ok(());
    }
    let cards: Vec<(ObjectId, PlayerId)> = g.found_all_after_move(creature).into_iter().map(|card| (card, you)).collect();
    if cards.is_empty() {
        return Ok(());
    }
    if let Some(&returned) = g.put_all_onto_battlefield(&cards)?.first() {
        g.attach(item.object, returned);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD,
            pay_to_return_and_attach,
            "Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {4}. If you do, return that card to the battlefield and attach this Equipment to it.",
        ),
        attach::equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[
        static_ability(Layer::Type, attach::attached_object, statics::creature_type_alone::<{ lands::sub(Subtype::Zombie) }>, EQUIPPED),
        static_ability(Layer::Color, attach::attached_object, black, EQUIPPED).continues(),
        static_ability(Layer::Ability, attach::attached_object, statics::have_intimidate, EQUIPPED).continues(),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, EQUIPPED).continues(),
    ],
    ..oracle::NIM_DEATHMANTLE
};
