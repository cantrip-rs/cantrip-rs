use cantrip_api::*;
use cantrip_mechanics::effects::that_creature_deals_damage_equal_to_its_power_to_first_target;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "When Be'lakor enters, you draw X cards and you lose X life, where X is the number of Demons you control" (CR 608.2h): counted once,
/// as the ability resolves (the ruling), Be'lakor among them if still there; any permanent with the type counts, the word read through
/// the text (CR 612.2). Prince of Chaos is an ability word (CR 207.2c).
fn draw_and_lose_per_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let demon = g.words(item.object).subtype(Subtype::Demon);
    let x = permanents_with_subtype_you_control(g, item.controller, demon) as u32;
    effects::draw(g, item, x)?;
    g.lose_life(item.controller, x as i32);
    Ok(())
}

/// Flying is a core keyword (CR 702.9). Lord of Torment is an ability word (CR 207.2c): the entering Demon is the one that deals the damage.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            draw_and_lose_per_demon,
            "Prince of Chaos \u{2014} When Be'lakor enters, you draw X cards and you lose X life, where X is the number of Demons you control.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Demon) }>),
            that_creature_deals_damage_equal_to_its_power_to_first_target,
            "Lord of Torment \u{2014} Whenever another Demon you control enters, it deals damage equal to its power to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::BELAKOR_THE_DARK_MASTER
};
