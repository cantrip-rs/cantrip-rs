use cantrip_api::*;
use cantrip_mechanics::{crew::crew, damage_target, lands, permanents_with_subtype_you_control, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red Hamster creature token (CR 111.4).
pub static HAMSTER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Hamster)
};

/// "Create three 1/1 red Hamster creature tokens, then it deals X damage to any target, where X is the number of Hamsters you
/// control." (CR 608.2c, 608.2h): X is counted once, after the tokens are there, and the Vehicle is the source of the damage, as
/// it last existed if it has left (CR 113.7a). With no legal target the whole ability does nothing (CR 608.2b).
fn hamsters_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HAMSTER, 3)?;
    g.end_sentence();
    let hamster = g.words(item.object).subtype(Subtype::Hamster);
    let x = permanents_with_subtype_you_control(g, item.controller, hamster) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Hamster) }, false, 1, 1>,
        "This Vehicle gets +1/+1 for each Hamster you control.",
    )],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            hamsters_then_damage,
            "Whenever this Vehicle attacks, create three 1/1 red Hamster creature tokens, then it deals X damage to any target, where X is the number of Hamsters you control.",
        )
        .targets(&[targets::ANY]),
        crew(3, "Crew 3"),
    ],
    ..oracle::ROLLING_HAMSPHERE
};

pub static EXTRA: &[&CardDef] = &[&HAMSTER];
