use cantrip_api::*;
use cantrip_mechanics::evoke;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn red_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::damage_divided_among_targets, "When this creature enters, it deals 4 damage divided as you choose among any number of target creatures and/or planeswalkers.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER.between(0, TargetSpec::COUNTED)])
            .divide(Divide { total: 4, reads: None }),
        evoke::sacrifice_trigger("When Fury enters, if its evoke cost was paid, its controller sacrifices it."),
    ],
    // Evoke: exile a red card from your hand rather than pay this spell's mana cost (CR 118.9).
    ways: &[evoke::way(evoke::exile_from_hand(red_card), "Evoke\u{2014}Exile a red card from your hand")],
    ..oracle::FURY
};
