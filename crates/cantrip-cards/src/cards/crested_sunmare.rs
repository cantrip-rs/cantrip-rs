use cantrip_api::*;
use cantrip_mechanics::statics::{have_indestructible, other_of_subtype_you_control};
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_mechanics::{history, lands, tokens};
use cantrip_oracle as oracle;

/// The 5/5 white Horse creature token (CR 111.4).
pub static HORSE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..token!(Horse)
};

fn create_a_horse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HORSE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Horse) }>, have_indestructible, "Other Horses you control have indestructible.")],
    // "At the beginning of each end step, if you gained life this turn" (CR 603.4): asked as the step begins and again as the
    // ability resolves.
    abilities: &[triggered(EACH_END_STEP, create_a_horse, "At the beginning of each end step, if you gained life this turn, create a 5/5 white Horse creature token.")
        .condition(history::you_gained_life_this_turn)],
    ..oracle::CRESTED_SUNMARE
};

pub static EXTRA: &[&CardDef] = &[&HORSE];
