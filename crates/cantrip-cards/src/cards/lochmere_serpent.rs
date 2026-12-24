use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Exile five target cards from an opponent's graveyard. Return this card from your graveyard to your hand" (CR 701.13a, 400.7):
/// the targets still legal are exiled together (CR 608.2b), then this card is returned if it is still the one in the graveyard.
fn exile_the_cards_and_return_this_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_targets(g, item)?;
    g.end_sentence();
    effects::return_this_to_hand(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}").and(Cost::sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>)),
            effects::this_cant_be_blocked_this_turn,
            "{U}, Sacrifice an Island: This creature can't be blocked this turn.",
        ),
        ability(
            cost("{B}").and(Cost::sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Swamp) }>)),
            effects::gain_life_then_draw::<1, 1>,
            "{B}, Sacrifice a Swamp: You gain 1 life and draw a card.",
        ),
        ability(
            cost("{U}{B}"),
            exile_the_cards_and_return_this_to_hand,
            "{U}{B}: Exile five target cards from an opponent's graveyard. Return this card from your graveyard to your hand. Activate only as a sorcery.",
        )
        .from(ZoneKind::Graveyard)
        .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD.between(5, 5).together(targets::IN_A_SINGLE_GRAVEYARD)])
        .sorcery_speed(),
    ],
    ..oracle::LOCHMERE_SERPENT
};
