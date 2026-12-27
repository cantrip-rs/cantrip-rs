use cantrip_api::*;
use cantrip_mechanics::{each_player_sacrifices, tokens};
use cantrip_oracle as oracle;

/// "Each player sacrifices three creatures of their choice. You create three Food tokens" (CR 101.4, 701.21a, 111.1): every player
/// chooses in turn order and the creatures are sacrificed together, then the Foods are made together.
fn each_player_sacrifices_three_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_sacrifices(g, item.object, 3, |q, id| q.chars(id).is(CardType::Creature))?;
    tokens::create(g, item.controller, &tokens::FOOD, 3)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_sacrifices_three_creatures), ..oracle::TASTE_OF_DEATH };
