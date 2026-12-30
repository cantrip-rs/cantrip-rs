use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to two target creatures you control. They gain vigilance and lifelink until end of turn"
/// (CR 122.1a, 611.2a, 608.2b): the counters go on each target still legal as the ability resolves, and then those same creatures
/// gain vigilance and lifelink, both at once.
fn counter_each_then_gain_vigilance_and_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    g.end_sentence();
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Lifelink);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    // "This land enters tapped." (CR 614.1d)
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(
            cost("{G}{W}{W}").and(TAP).and(SACRIFICE_THIS),
            counter_each_then_gain_vigilance_and_lifelink,
            "{G}{W}{W}, {T}, Sacrifice this land: Put a +1/+1 counter on each of up to two target creatures you control. They gain vigilance and lifelink until end of turn. Activate only as a sorcery.",
        )
        .targets(&[up_to(2, targets::CREATURE_YOU_CONTROL.filter)])
        .sorcery_speed(),
    ],
    ..oracle::BRETAGARD_STRONGHOLD
};
