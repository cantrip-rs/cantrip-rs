use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::pump;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS_ALONE;
use cantrip_oracle as oracle;

/// "It gets +1/+1 until end of turn for each other creature you control." (CR 608.2h, 611.2c): "you" is the Equipment's
/// controller; the other creatures are counted as this resolves and the bonus is then fixed. Nothing for a creature that has
/// left (CR 400.7).
fn bonus_for_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let others = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != attacker && g.chars(id).is(CardType::Creature))
        .count() as i32;
    pump(g, item.object, attacker, others, others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_ATTACKS_ALONE,
            bonus_for_the_others,
            "Whenever equipped creature attacks alone, it gets +1/+1 until end of turn for each other creature you control.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::SIGIL_OF_VALOR
};
