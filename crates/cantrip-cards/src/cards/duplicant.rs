use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The one static ability, printed on each layer's part of it (CR 613.6).
const HAS_THOSE_OF_THE_LAST: &str = "As long as a card exiled with this creature is a creature card, this creature has the power, toughness, and creature types of the last creature card exiled with it. It's still a Shapeshifter.";

/// "You may exile target nontoken creature": of a merged or melded permanent exiled, its controller chooses the relative timestamps of
/// the cards it became (CR 731.3b, the 2020-08-07 ruling), which say which is the last creature card.
fn may_exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let exiled = g.exile_with(&[creature], g.linked(item), false);
    g.order_exiled(item.controller, &exiled)
}

/// The characteristics of "the last creature card exiled with it" (CR 607.2a, 613.7d): of the cards exiled with this creature that are
/// creature cards in exile, whoever owns them, the one with the latest timestamp (the 2020-08-07 ruling). None with no such card.
fn last_creature_card(view: &dyn LayerQuery, source: ObjectId) -> Option<Chars> {
    let mut exiled = view.exiled_with(view.linked_to(source));
    exiled.sort_by_key(|&card| view.state().obj(card).timestamp);
    exiled.into_iter().rev().map(|card| view.chars(card)).find(|theirs| theirs.is(CardType::Creature))
}

/// "... has the creature types of the last creature card exiled with it. It's still a Shapeshifter." (CR 205.1a, 613.1d, layer 4): that
/// card's creature types in place of its own, and Shapeshifter, a word of its text (CR 612.1); its other subtypes stay.
fn its_creature_types(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(theirs) = last_creature_card(view, source) {
        let kept = chars.subtypes.iter().filter(|t| !t.is_creature_type());
        let taken = theirs.subtypes.iter().filter(|t| t.is_creature_type());
        chars.subtypes = kept.chain(taken).fold(SubtypeSet::NONE, SubtypeSet::with).with(view.words(source).subtype(Subtype::Shapeshifter));
    }
}

/// "... has the power [and] toughness ... of the last creature card exiled with it" (CR 613.4b, layer 7b): what a
/// characteristic-defining ability of the card gives it in exile included, and kept up to date (the 2020-08-07 rulings).
fn its_power_and_toughness(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(theirs) = last_creature_card(view, source) {
        chars.power = theirs.power;
        chars.toughness = theirs.toughness;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_exile_it,
        "Imprint \u{2014} When this creature enters, you may exile target nontoken creature.",
    )
    .targets(&[targets::NONTOKEN_CREATURE])],
    statics: &[
        static_ability(Layer::Type, statics::itself, its_creature_types, HAS_THOSE_OF_THE_LAST),
        static_ability(Layer::PtSet, statics::itself, its_power_and_toughness, HAS_THOSE_OF_THE_LAST).continues(),
    ],
    ..oracle::DUPLICANT
};
