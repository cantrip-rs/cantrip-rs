use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a land." The land keeps the types and
/// abilities it had (CR 205.1b); the creature type is a word of this card's text (CR 612.2).
fn becomes_a_construct_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let construct = g.words(item.object).subtype(Subtype::Construct);
    animate(g, item.object, item.object, &Animation {
        power: 2,
        toughness: 3,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[construct],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    }, Duration::EndOfTurn);
    Ok(())
}

/// "Tap that creature and it doesn't untap during its controller's next untap step" (CR 701.26a, 502.3): the creature this land dealt
/// damage to, if it is still on the battlefield (CR 400.7), through the next untap step of whoever controls it then.
fn tap_that_creature_and_it_doesnt_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if targets::permanent(g, creature) {
        g.tap(creature);
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{S}"), becomes_a_construct_this_turn, "{1}{S}: Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a land."),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            tap_that_creature_and_it_doesnt_untap,
            "Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::FROSTWALK_BASTION
};
