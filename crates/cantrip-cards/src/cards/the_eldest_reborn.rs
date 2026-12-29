use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, targets};
use cantrip_oracle as oracle;

/// I: "Each opponent sacrifices a creature or planeswalker of their choice." (CR 701.21a, 101.4).
fn each_opponent_sacrifices_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| {
        q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker)
    })
}

/// "Target creature or planeswalker card from a graveyard" (CR 115.1): any player's.
fn creature_or_planeswalker_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature, CardType::Planeswalker])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, each_opponent_sacrifices_one, "I \u{2014} Each opponent sacrifices a creature or planeswalker of their choice."),
        chapter(2, effects::each_opponent_discards_cards::<1>, "II \u{2014} Each opponent discards a card."),
        chapter(3, effects::return_first_target_to_battlefield, "III \u{2014} Put target creature or planeswalker card from a graveyard onto the battlefield under your control.")
            .targets(&[target(creature_or_planeswalker_card)]),
    ],
    ..oracle::THE_ELDEST_REBORN
};
