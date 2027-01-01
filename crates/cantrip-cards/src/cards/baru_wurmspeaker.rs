use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

/// The 4/4 green Wurm creature token (CR 111.4).
pub static WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Wurm)
};

/// "Create a 4/4 green Wurm creature token." (CR 111.1)
fn create_a_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WURM, 1)?;
    Ok(())
}

/// "This ability costs {X} less to activate, where X is the greatest power among Wurms you control." (CR 601.2f by way of
/// 602.2b, 118.7a): only generic mana comes off, so {G} is always owed; with no Wurm, or none with power above zero, X is 0
/// (CR 107.1b). The type is read through the words of this card (CR 612.2).
fn greatest_wurm_power_less(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let wurm = q.words(asker.source).subtype(Subtype::Wurm);
    let greatest = q
        .permanents_of(asker.controller)
        .into_iter()
        .map(|id| q.chars(id))
        .filter(|c| c.has_subtype(wurm))
        .filter_map(|c| c.power)
        .max()
        .unwrap_or(0);
    CostDelta::less(greatest.max(0) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{G}, {T}"),
        create_a_wurm,
        "{7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X} less to activate, where X is the greatest power among Wurms you control.",
    )
    .cost_change(greatest_wurm_power_less)],
    statics: &[
        static_ability(Layer::Ability, statics::your_of_subtype::<{ lands::sub(Subtype::Wurm) }>, statics::have_trample, "Wurms you control get +2/+2 and have trample."),
        static_ability(Layer::PtModify, statics::your_of_subtype::<{ lands::sub(Subtype::Wurm) }>, statics::plus_pt::<2, 2>, "Wurms you control get +2/+2 and have trample.").continues(),
    ],
    ..oracle::BARU_WURMSPEAKER
};

pub static EXTRA: &[&CardDef] = &[&WURM];
