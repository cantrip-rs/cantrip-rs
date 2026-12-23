use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const SACRIFICE_TWO: Question =
    Question::new("SacrificeTwo", "sacrifice two creatures?", "If you do, {subject} is sacrificed", "Sacrifice two creatures", "Don't sacrifice").no_default();

/// "When this creature enters, any player may sacrifice two creatures of their choice. If a player does, sacrifice this creature."
/// (CR 101.4, 608.2d, 701.21a): each player in turn order sacrifices two creatures they control, the Pangolin itself perhaps one of its
/// controller's, or none. A player with fewer than two can't and is not asked (CR 118.3).
fn any_player_may_sacrifice_two_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::any_player_may(
        g,
        item,
        |g, player| g.may_pay(g.item_asker(item, player), item.object, sacrifice(2, targets::filters::creature), &SACRIFICE_TWO),
        effects::sacrifice_self,
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        any_player_may_sacrifice_two_creatures,
        "When this creature enters, any player may sacrifice two creatures of their choice. If a player does, sacrifice this creature.",
    )],
    ..oracle::PROWLING_PANGOLIN
};
