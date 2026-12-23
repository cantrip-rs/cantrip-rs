use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_mechanics::{animate, effects, Animation};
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

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{S}"), becomes_a_construct_this_turn, "{1}{S}: Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a land."),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            effects::tap_that_creature_and_it_doesnt_untap,
            "Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::FROSTWALK_BASTION
};
