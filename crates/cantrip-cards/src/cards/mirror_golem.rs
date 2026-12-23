use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature has protection from each of the exiled card's card types" (CR 702.16a, 205.2a, 613.1f): the card types the card
/// has in exile, those of every card exiled with it (CR 607.3).
fn protection_from_the_exiled_cards_types(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_with(view.linked_to(source)) {
        chars.protection_types = TypeSet(chars.protection_types.0 | view.chars(card).types.0);
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_exile_first_target_with_this,
        "Imprint \u{2014} When this creature enters, you may exile target card from a graveyard.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        protection_from_the_exiled_cards_types,
        "This creature has protection from each of the exiled card's card types. (Artifact, battle, creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)",
    )],
    ..oracle::MIRROR_GOLEM
};
