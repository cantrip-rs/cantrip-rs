use cantrip_api::*;
use cantrip_mechanics::{prevention, protection};
use cantrip_oracle as oracle;

const RED: u8 = ColorSet::of(Color::Red).0;

/// "Sacrifice this creature: Prevent all damage a red source of your choice would deal this turn." (CR 615.1, 609.7a): the red
/// source is chosen as the ability resolves (`prevention::a_source_of_colors`), and all of its damage this turn is prevented, to
/// whatever it would be dealt to (CR 615.4), as long as it is still red then (CR 609.7b). Nothing is prevented if there is no
/// red source to choose.
fn prevent_chosen_red_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = prevention::choose_source(g, item, prevention::a_source_of_colors::<RED>())? else { return Ok(()) };
    g.add_effect(
        item.object,
        source,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    abilities: &[ability(
        SACRIFICE_THIS,
        prevent_chosen_red_source,
        "Sacrifice this creature: Prevent all damage a red source of your choice would deal this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        applies: prevention::from_chosen_source_of_colors::<RED>,
        text: "Prevent all damage a red source of your choice would deal this turn.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::BURRENTON_FORGE_TENDER
};
