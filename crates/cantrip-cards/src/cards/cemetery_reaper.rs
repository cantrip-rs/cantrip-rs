use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{exile_target, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token." (CR 701.13a, 111.1): with the
/// target illegal the ability does not resolve at all (CR 608.2b).
fn exile_and_make_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>,
        plus_pt::<1, 1>,
        "Other Zombie creatures you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{2}{B}, {T}"),
        exile_and_make_a_zombie,
        "{2}{B}, {T}: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::CEMETERY_REAPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
