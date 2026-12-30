use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{commander, effects, prevention};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to creatures you control" (CR 615.1): combat damage of any source whose
/// target is a creature the ability's controller controls. The card's first granted prevention, about no object (`Target::None`).
fn combat_damage_to_creatures_you_control(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && prevention::damage_to_creatures_you_control(q, asker, d)
}

/// "Lieutenant — At the beginning of combat on your turn, if you control your commander, prevent all combat damage that would be dealt to
/// creatures you control this turn. Other creatures you control gain vigilance until end of turn." (CR 615.1, 611.2a, 702.20a): the
/// prevention the card lists first in `granted_preventions`, and vigilance for each other creature you control as it resolves.
/// The creatures gaining vigilance are the ones on the battlefield then (CR 611.2c), so one that enters later does not gain it.
fn prevent_combat_damage_to_your_creatures_and_grant_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_this_turn(g, item, 0);
    g.end_sentence();
    effects::other_creatures_you_control_gain(g, item, &[Keyword::Vigilance]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        prevent_combat_damage_to_your_creatures_and_grant_vigilance,
        "Lieutenant \u{2014} At the beginning of combat on your turn, if you control your commander, prevent all combat damage that would be dealt to creatures you control this turn. Other creatures you control gain vigilance until end of turn.",
    )
    // The lieutenant's intervening "if" (CR 603.4, 207.2c, 903.3d): asked as combat begins and again as the ability resolves.
    .condition(commander::you_control_your_commander)],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt to creatures you control this turn.",
        applies: combat_damage_to_creatures_you_control,
        ..prevention::COMBAT_DAMAGE
    }],
    ..oracle::LOYAL_UNICORN
};
