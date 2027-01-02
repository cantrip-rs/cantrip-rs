use cantrip_api::*;
use cantrip_mechanics::{attach, protection, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature dies, exile it." (CR 603.10a, 400.7, 607.2a): the card it became, if it is still in that
/// graveyard, exiled with this Equipment. A token has ceased to exist.
fn exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The same is true for first strike,
/// double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance." (CR
/// 607.2a, 613.1f): the cards exiled with this object, so a new object that was this card has none (the 2022-02-18 ruling), each
/// with its variants of hexproof and protection.
fn keywords_of_the_exiled_cards(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_with(view.linked_to(source)) {
        protection::gain_its_keywords(view, card, chars);
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ATTACHED_CREATURE_DIES_ABOUT_IT, exile_it, "Whenever equipped creature dies, exile it."),
        attach::equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            keywords_of_the_exiled_cards,
            "As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.",
        ),
    ],
    ..oracle::EATER_OF_VIRTUE
};
