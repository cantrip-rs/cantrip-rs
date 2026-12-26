use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, pump};
use cantrip_oracle as oracle;

/// "+2: Untap all creatures you control. Those creatures get +1/+1 until end of turn." (CR 608.2c, 611.2c): "those creatures" are the
/// ones you controlled as it told them to untap, one that was untapped already too, and one that untapping gave back to
/// another player (Rubinia Soulsinger's, once Rubinia is no longer tapped).
fn untap_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.untap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for id in creatures {
            pump(g, item.object, id, 1, 1);
        }
    });
    Ok(())
}

fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let keywords = Keywords::of(&[Keyword::Indestructible]);
    effects::planeswalker_becomes_creature_preventing_damage(g, item, (5, 5), None, &[Subtype::Human, Subtype::Soldier], keywords, 0);
    Ok(())
}

/// "−10: Creatures you control get +2/+2 until end of turn. Tap all creatures your opponents control."
fn pump_and_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_get::<2, 2>(g, item)?;
    g.end_sentence();
    effects::tap_each_creature_opponents_control(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), untap_and_pump, "+2: Untap all creatures you control. Those creatures get +1/+1 until end of turn."),
        ability(
            loyalty(0),
            becomes_a_creature,
            "0: Until end of turn, Gideon becomes a 5/5 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn.",
        ),
        ability(loyalty(-10), pump_and_tap, "\u{2212}10: Creatures you control get +2/+2 until end of turn. Tap all creatures your opponents control."),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to him this turn.")],
    ..oracle::GIDEON_MARTIAL_PARAGON
};
