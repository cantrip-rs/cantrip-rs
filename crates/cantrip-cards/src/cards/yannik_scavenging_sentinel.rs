use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{choose, effects, partner_with, select, targets};
use cantrip_oracle as oracle;

/// "When Yannik enters, exile another creature you control until Yannik leaves the battlefield. When you do, distribute X
/// +1/+1 counters among any number of target creatures, where X is the exiled creature's power" (CR 610.3, 603.12, 608.2c). The
/// creature is not targeted (CR 601.2c): it is chosen as the ability resolves, from those you control other than Yannik,
/// and exiled until Yannik leaves (CR 610.3). "When you do" triggers only if it was exiled, carrying X as the creature's power
/// as it last was on the battlefield (CR 608.2h). With no other creature, or with Yannik gone already (CR 610.3b), nothing
/// is exiled and nothing triggers.
fn exile_another_creature_until_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    let rule = select::another_creature_permanents(select::exactly(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, others, rule)?;
    let Some(&creature) = chosen.first() else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0) as u32;
    let exiled = g.exile_with(&[creature], g.linked(item), true);
    if exiled.is_empty() {
        return Ok(());
    }
    let this = g.card_id(&CARD);
    g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Nikara, Lair Scavenger",
            "Partner with Nikara, Lair Scavenger"
        ),
        triggered(
            THIS_ENTERS,
            exile_another_creature_until_leaves,
            "When Yannik enters, exile another creature you control until Yannik leaves the battlefield. When you do, distribute X +1/+1 counters among any number of target creatures, where X is the exiled creature's power.",
        ),
    ],
    // "Distribute X +1/+1 counters among any number of target creatures" (CR 601.2d, 603.12): the reflexive ability's targets are
    // chosen as it goes on the stack, any number of creatures, and X is the count it was given; each target its share of X.
    delayed: &[delayed_trigger(
        effects::distribute_plus_one_counters,
        "When you do, distribute X +1/+1 counters among any number of target creatures, where X is the exiled creature's power.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }])
    .divide(Divide { total: TargetSpec::COUNTED, reads: None })],
    ..oracle::YANNIK_SCAVENGING_SENTINEL
};
