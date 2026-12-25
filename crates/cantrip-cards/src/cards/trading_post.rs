use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The four abilities, each "{1}, {T}" plus a cost: discard a card, pay 1 life, sacrifice a creature, sacrifice an artifact. All
/// are paid as the ability is activated; the artifact sacrificed may be Trading Post itself (CR 701.21a, 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}, {T}").and(discard_cards(1)), |g, item| effects::gain_life(g, item, 4), "{1}, {T}, Discard a card: You gain 4 life."),
        ability(cost("{1}, {T}").and(life(1)), tokens::create_a_goat, "{1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token."),
        ability(
            cost("{1}, {T}").and(sacrifice(1, targets::filters::creature)),
            effects::return_first_target_to_hand,
            "{1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard to your hand.",
        )
        .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
        ability(cost("{1}, {T}").and(sacrifice(1, targets::filters::artifact)), |g, item| effects::draw(g, item, 1), "{1}, {T}, Sacrifice an artifact: Draw a card."),
    ],
    ..oracle::TRADING_POST
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOAT];
