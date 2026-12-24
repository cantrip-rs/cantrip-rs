use cantrip_api::*;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice." (CR 701.21a, 101.4)
fn edict(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, edict, "When Ultimo enters, each opponent sacrifices a creature of their choice."),
        ability(cost("{2}{B}").and(DISCARD_THIS), edict, "{2}{B}, Discard this card: Each opponent sacrifices a creature of their choice.").from(ZoneKind::Hand),
    ],
    ..oracle::ULTIMO_CIVILIZATIONS_END
};
