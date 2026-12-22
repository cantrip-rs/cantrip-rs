use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "All creatures get -4/-4 until end of turn. You become the monarch." The creatures of every player are shrunk as the
/// spell resolves (CR 611.2c), and whoever cast it becomes the monarch (CR 726.1), whether or not there is a creature.
fn all_creatures_get_minus_four_and_you_become_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -4, -4);
    effects::become_monarch(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], all_creatures_get_minus_four_and_you_become_the_monarch), ..oracle::FEAST_OF_SUCCESSION };
