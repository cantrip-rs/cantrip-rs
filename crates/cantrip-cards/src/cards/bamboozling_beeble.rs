use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

/// The effect is about the targeted player's next roll of one or more dice, whoever has them roll (CR 611.2c, 614.1a), and is over with
/// the turn. This ability's controller chooses which roll to ignore after seeing all of them (CR 706.6), as the dice are rolled.
fn one_more_die_and_you_ignore_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.state().target(item, 0).player() {
        g.add_player_effect(item.controller, item.object, EffectKind::NextRollOneMoreAndIgnoreOne(player), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from_subtype::<{ Subtype::Robot as u16 }>("Protection from Robots")],
    abilities: &[ability(
        cost("{1}").and(TAP),
        one_more_die_and_you_ignore_one,
        "{1}, {T}: The next time target player would roll one or more dice this turn, instead they roll that many dice plus one and you choose one of those rolls to ignore.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BAMBOOZLING_BEEBLE
};
