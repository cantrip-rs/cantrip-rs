use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{ward, MAGECRAFT}};
use cantrip_oracle as oracle;

/// "This spell costs {8} less to cast if you have eight or more instant and/or sorcery cards in your graveyard" (CR 601.2f, 118.7):
/// judged as the total cost is determined, on the cards in the caster's graveyard as they are then. Only the generic {8} is taken
/// off, so the {U}{U} stays (CR 118.7a), and the mana value stays 10.
fn eight_or_more_instant_and_sorcery_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let cards = q.state().graveyard_cards(player).filter(|&id| q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery)).count();
    if cards >= 8 { CostDelta::less(8) } else { CostDelta::NONE }
}

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature has base power and toughness 8/8 until end
/// of turn." (CR 207.2c, 603.2, 613.4b, 611.2a): the target is a creature, so it may be your own or an opponent's.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<8>("Ward {8} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {8}.)"),
        triggered(MAGECRAFT, effects::set_first_target_base_pt::<8, 8>, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature has base power and toughness 8/8 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    own_cost_changes: &[eight_or_more_instant_and_sorcery_in_your_graveyard],
    ..oracle::OCTAVIA_LIVING_THESIS
};
