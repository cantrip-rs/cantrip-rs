use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player loses 2 life. You draw two cards." (CR 119.3, 101.4, 121.1): every player loses the life, then the controller draws.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_loses_life::<2>(g, item)?;
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CRUSHING_DISAPPOINTMENT };
