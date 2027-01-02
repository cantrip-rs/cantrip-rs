use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets, triggers};
use cantrip_oracle as oracle;

/// "Target legendary creature card in your graveyard" (CR 115.1, 205.4a).
fn legendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Target legendary creature card in your graveyard gains escape until end of turn" (CR 702.138a): the card's delayed ability 0.
fn it_gains_escape(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    escape::first_target_gains_it(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::surveil(g, item, 3), "When this artifact enters, surveil 3."),
        ability(
            TAP,
            it_gains_escape,
            "{T}: Target legendary creature card in your graveyard gains escape until end of turn. The escape cost is equal to its mana cost plus exile three other cards from your graveyard. (You may cast it from your graveyard for its escape cost this turn.)",
        )
        .targets(&[target(legendary_creature_card_in_your_graveyard)]),
    ],
    delayed: &[escape::given::<3>()],
    lasting_ways: &[escape::given_way::<3>()],
    ..oracle::CONFESSION_DIAL
};
