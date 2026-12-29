use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gains indestructible until end of turn" (CR 303.4, 608.2h): the ability the returned Aura has.
fn enchanted_creature_gains_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Indestructible);
    Ok(())
}

/// "It's an Aura enchantment with enchant creature you control and "[...]," and it loses all other abilities" (CR 614.12): with
/// the `delayed` ability 0.
static AS_AURA: EntersAs = EntersAs { aura: true, abilities: &[0], loses_other_abilities: true, ..EntersAs::NONE };

pub static CARD: CardDef = CardDef {
    becomes_aura_enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[
        ability(cost("{G}{W}"), effects::this_gains_indestructible, "{G}{W}: This creature gains indestructible until end of turn."),
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::return_it_as(g, item, &AS_AURA),
            "When this creature dies, return it to the battlefield. It's an Aura enchantment with enchant creature you control and \"{G}{W}: Enchanted creature gains indestructible until end of turn,\" and it loses all other abilities.",
        ),
    ],
    delayed: &[ability(cost("{G}{W}"), enchanted_creature_gains_indestructible, "{G}{W}: Enchanted creature gains indestructible until end of turn.")],
    ..oracle::BRONZEHIDE_LION
};
