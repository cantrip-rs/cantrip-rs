use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::delayed;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Kari Zev attacks, create Ragavan, a legendary 2/1 red Monkey creature token. Ragavan enters tapped and attacking. Exile
/// that token at end of combat." (CR 508.4, 603.7, 111.4). The token is never declared as an attacker, and the delayed ability at end
/// of combat is about the token made (CR 400.7).
fn create_ragavan_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ragavan = g.card_id(&RAGAVAN);
    let made = create_attacking_of_your_choice(g, item.controller, item.object, ragavan, 1, true)?;
    delayed::at_end_of_combat_about(g, item, 0, &made);
    Ok(())
}

/// Ragavan, a legendary 2/1 red Monkey creature token (CR 111.4, 205.4a).
pub static RAGAVAN: CardDef = CardDef {
    name: "Ragavan",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Monkey]),
    power: Some(2),
    toughness: Some(1),
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        create_ragavan_attacking,
        "Whenever Kari Zev attacks, create Ragavan, a legendary 2/1 red Monkey creature token. Ragavan enters tapped and attacking. Exile that token at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that token at end of combat.")],
    ..oracle::KARI_ZEV_SKYSHIP_RAIDER
};

pub static EXTRA: &[&CardDef] = &[&RAGAVAN];
