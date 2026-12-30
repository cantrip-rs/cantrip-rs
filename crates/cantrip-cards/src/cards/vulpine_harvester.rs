use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

/// The attackers' power is read as this resolves, of one that has left the battlefield as it last was there (CR 608.2h; its ruling).
fn return_it_if_small_enough(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let total: i64 = g.event_objects(item).iter().map(|&attacker| i64::from(targets::power_or_last_known(g, attacker))).sum();
    if i64::from(g.mana_value(artifact)) <= total {
        g.put_onto_battlefield(artifact, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Phyrexian) }>),
        return_it_if_small_enough,
        "Whenever one or more Phyrexians you control attack, return target artifact card from your graveyard to the battlefield if its mana value is less than or equal to their total power.",
    )
    .once_per_batch()
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::VULPINE_HARVESTER
};
