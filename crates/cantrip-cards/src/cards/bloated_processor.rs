use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Another Phyrexian" for the sacrifice (CR 701.21a, 109.1): a permanent other than this creature with the creature type Phyrexian,
/// read through the words of this card's text (CR 612). The permanents a cost can sacrifice are the paying player's own.
fn another_phyrexian(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Phyrexian))
}

/// "When this creature dies, incubate X, where X is its power" (CR 701.53a, 608.2h): the power is the one it had on the battlefield
/// (`power_or_last_known`), so a creature that grew with counters incubates that many.
fn incubate_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0);
    tokens::incubate(g, item.controller, power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, another_phyrexian),
            effects::plus_one_counter_on_this,
            "Sacrifice another Phyrexian: Put a +1/+1 counter on this creature.",
        ),
        triggered(triggers::THIS_DIES, incubate_its_power, "When this creature dies, incubate X, where X is its power."),
    ],
    ..oracle::BLOATED_PROCESSOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
