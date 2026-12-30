use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Cast any number of cards exiled with this creature without paying their mana costs." (CR 607.2a, 608.2g, 118.9): the link outlives this
/// creature (CR 113.7a), and a card not cast stays exiled.
fn cast_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    choose::cast_any_number_free(g, item.controller, item.object, &cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}").and(TAP),
            effects::exile_first_target_with_this,
            "{R}, {T}: Exile target instant or sorcery card from your graveyard.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD]),
        ability(
            cost("{1}{R}").and(TAP).and(SACRIFICE_THIS),
            cast_the_exiled_cards,
            "{1}{R}, {T}, Sacrifice this creature: Cast any number of cards exiled with this creature without paying their mana costs.",
        ),
    ],
    ..oracle::IZZET_CHEMISTER
};
