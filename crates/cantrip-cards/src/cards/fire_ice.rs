use cantrip_api::*;
use cantrip_mechanics::{damage_divided, effects, targets};
use cantrip_oracle as oracle;

/// "Tap target permanent. Draw a card." (CR 701.26a, 121.1): if the permanent has become an illegal target, the spell does
/// nothing at all (CR 608.2b).
fn tap_it_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    effects::draw(g, item, 1)
}

/// "Fire deals 2 damage divided as you choose among one or two targets." (CR 601.2d): the targets and each one's share
/// are fixed as it is cast, and a target that has since become illegal is left out with its share (CR 608.2b).
fn fire_deals_2_damage_divided(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static FIRE: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 2)], fire_deals_2_damage_divided),
    divide: Some(Divide { total: 2, reads: None }),
    ..oracle::FIRE
};

pub static ICE: CardDef = CardDef { spell: spell(&[targets::PERMANENT], tap_it_then_draw), ..oracle::ICE };

pub static CARD: CardDef = CardDef { split: Some((&FIRE, &ICE)), ..oracle::FIRE_ICE };

pub static EXTRA: &[&CardDef] = &[&FIRE, &ICE];
