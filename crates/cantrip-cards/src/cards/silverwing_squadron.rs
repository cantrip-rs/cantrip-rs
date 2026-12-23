use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of
/// opponents you have" (CR 603.2, 111.1): one for each opponent, counted as the ability resolves (CR 608.2h).
fn create_a_knight_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::KNIGHT, opponents)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Silverwing Squadron's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_a_knight_for_each_opponent,
        "Whenever this creature attacks, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of opponents you have.",
    )],
    ..oracle::SILVERWING_SQUADRON
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
