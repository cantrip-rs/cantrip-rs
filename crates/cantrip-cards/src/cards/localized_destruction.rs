use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You get {E}, then you may pay one or more {E}. If you do, each creature you control with power equal to the amount of {E} paid this
/// way gains indestructible until end of turn. Destroy all creatures." (CR 107.14, 611.2c, 702.12b): the creatures are those with that
/// power as this resolves; paying none is not paying, so a creature with power 0 is never spared.
fn spare_those_with_the_power_paid_then_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::you_get_energy::<1>(g, item)?;
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)?;
    if paid > 0 {
        let spared: Vec<ObjectId> = g
            .permanents_of(you)
            .into_iter()
            .filter(|&id| {
                let chars = g.chars(id);
                chars.is(CardType::Creature) && chars.power == Some(paid as i32)
            })
            .collect();
        instruction(g, |g| {
            for &creature in &spared {
                effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
            }
        });
    }
    g.end_sentence();
    effects::destroy_all_creatures(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], spare_those_with_the_power_paid_then_destroy), ..oracle::LOCALIZED_DESTRUCTION };
