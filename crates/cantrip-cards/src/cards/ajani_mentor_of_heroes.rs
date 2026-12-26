use cantrip_api::*;
use cantrip_mechanics::{effects, library::{self, Rest}, targets};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal an Aura, creature, or planeswalker card from among them and put it
/// into your hand. Put the rest on the bottom of your library in any order." (CR 701.20a, 401.4).
fn look_for_a_hero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wanted = |c: &Chars| c.has_subtype(Subtype::Aura) || c.is(CardType::Creature) || c.is(CardType::Planeswalker);
    library::look_at_top(g, item.controller, item.object, 4, (0, 1), true, wanted, Rest::BottomChosen).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::distribute_plus_one_counters,
            "+1: Distribute three +1/+1 counters among one, two, or three target creatures you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(1, 3)])
        .divide(Divide { total: 3, reads: None }),
        ability(
            loyalty(1),
            look_for_a_hero,
            "+1: Look at the top four cards of your library. You may reveal an Aura, creature, or planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
        ability(loyalty(-8), effects::gain_life_amount::<100>, "\u{2212}8: You gain 100 life."),
    ],
    ..oracle::AJANI_MENTOR_OF_HEROES
};
