use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Rain of Blades deals 1 damage to each attacking creature." (CR 608.2, 120.3).
fn rain_of_blades_deals_1_damage_attacking(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    let recipients_0 = {
        let q: &dyn Query = g;
        q.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| {
                q.is_attacking(id)
                    && q.chars(id).is(CardType::Creature)
            })
            .collect::<Vec<ObjectId>>()
            .into_iter()
            .map(Target::Object)
            .collect::<Vec<Target>>()
    };
    let batch: Vec<(ObjectId, Target, u32)> = recipients_0
        .iter()
        .map(|t| (item.object, *t, 1u32))
        .collect();
    g.damage_together(&batch);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], rain_of_blades_deals_1_damage_attacking),
    ..oracle::RAIN_OF_BLADES
};
