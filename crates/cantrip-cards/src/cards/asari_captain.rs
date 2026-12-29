use cantrip_api::*;
use cantrip_mechanics::triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE;
use cantrip_mechanics::pump;
use cantrip_oracle as oracle;

/// "It gets +1/+0 until end of turn for each Samurai or Warrior you control." (CR 608.2h, 612.2): counted once, as the ability
/// resolves, the attacker included; a permanent that is both is one. Nothing once the attacker has left (CR 400.7).
fn attacker_gets_one_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let words = g.words(item.object);
    let (samurai, warrior) = (words.subtype(Subtype::Samurai), words.subtype(Subtype::Warrior));
    let count = g.permanents_of(item.controller).into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.has_subtype(samurai) || chars.has_subtype(warrior)
        })
        .count() as i32;
    pump(g, item.object, attacker, count, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        attacker_gets_one_for_each,
        "Whenever a Samurai or Warrior you control attacks alone, it gets +1/+0 until end of turn for each Samurai or Warrior you control.",
    )],
    ..oracle::ASARI_CAPTAIN
};
