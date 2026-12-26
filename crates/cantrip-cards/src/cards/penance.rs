use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Black or red": the two colors the source may have (CR 105.1).
const BLACK_OR_RED: u8 = ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0;

/// "The next time a black or red source of your choice would deal damage this turn, prevent that damage." (CR 609.7a, 615.8): damage
/// to anyone and anything, not only to the ability's controller (`Target::None`).
fn next_time_black_or_red_source_would_deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(source) = prevention::choose_source(g, item, prevention::a_source_of_colors::<BLACK_OR_RED>())? {
        g.add_effect(
            item.object,
            source,
            EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::NextTime },
            Duration::EndOfTurn,
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        put_cards_from_hand_on_top_of_library(1),
        next_time_black_or_red_source_would_deal_damage,
        "Put a card from your hand on top of your library: The next time a black or red source of your choice would deal damage this turn, prevent that damage.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        applies: prevention::from_chosen_source_of_colors::<BLACK_OR_RED>,
        text: "The next time a black or red source of your choice would deal damage this turn, prevent that damage.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::PENANCE
};
