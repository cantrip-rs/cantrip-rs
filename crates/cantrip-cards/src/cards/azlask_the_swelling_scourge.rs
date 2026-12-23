use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Azlask or another colorless creature you control dies" (CR 700.4, 603.10a, 105.2c): each as it last was on the
/// battlefield, its colors and its controller too, so those that die together trigger it once each. Azlask itself triggers it
/// whatever its color.
fn azlask_or_a_colorless_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        q.chars(old).is(CardType::Creature) && q.chars(old).colors.is_empty()
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Creatures you control get +X/+X until end of turn, where X is the number of experience counters you have" (CR 611.2c, 608.2h),
/// then "Scions and Spawns you control gain indestructible and annihilator 1 until end of turn": the permanents of either type
/// (CR 109.2), the type words read through Azlask's text (CR 612.2). None that enters later gets either.
fn swell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().player(item.controller).experience() as i32;
    effects::pump_creatures_you_control(g, item, x, x);
    g.end_sentence();
    let words = g.words(item.object);
    let (scion, spawn) = (words.subtype(Subtype::Scion), words.subtype(Subtype::Spawn));
    let brood: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(scion) || g.chars(id).has_subtype(spawn))
        .collect();
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for id in brood {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Indestructible);
            g.add_effect(item.object, id, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, azlask_or_a_colorless_creature_dies),
            |g, item| {
                g.give_experience(item.controller, 1);
                Ok(())
            },
            "Whenever Azlask or another colorless creature you control dies, you get an experience counter.",
        ),
        ability(
            cost("{W}{U}{B}{R}{G}"),
            swell,
            "{W}{U}{B}{R}{G}: Creatures you control get +X/+X until end of turn, where X is the number of experience counters you have. Scions and Spawns you control gain indestructible and annihilator 1 until end of turn.",
        ),
    ],
    // The granted annihilator 1 (the card's delayed ability 0).
    delayed: &[triggers::annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)")],
    ..oracle::AZLASK_THE_SWELLING_SCOURGE
};
