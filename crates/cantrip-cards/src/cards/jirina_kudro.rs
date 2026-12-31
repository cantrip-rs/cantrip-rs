use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{commander, lands, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human Soldier creature token for each time you've cast a commander from the command zone this game" (CR 603.2,
/// 903.8): every cast of any commander you own from the command zone, counted as the ability resolves, a cast in response included.
/// Zero casts make no token.
fn create_a_human_soldier_for_each_commander_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = commander::times_cast_from_the_command_zone(&*g, item.controller);
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, times)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>,
        plus_pt::<2, 0>,
        "Other Humans you control get +2/+0.",
    )],
    abilities: &[triggered(
        THIS_ENTERS,
        create_a_human_soldier_for_each_commander_cast,
        "When Jirina Kudro enters, create a 1/1 white Human Soldier creature token for each time you've cast a commander from the command zone this game.",
    )],
    ..oracle::JIRINA_KUDRO
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
