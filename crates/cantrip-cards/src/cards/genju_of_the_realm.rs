use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

const LEGENDARY: Supertypes = Supertypes { basic: false, legendary: true, snow: false, world: false };

/// "{2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample until end of turn. It's still a land." (CR 611.2a,
/// 613.1d, 613.1f, 205.4a). The animation is the shared Genju one; the legendary supertype is one more effect of the same
/// instruction (CR 613.6), added to the enchanted land with the Aura as its source, as Tenth District Hero does. No color is
/// named, so the land keeps its own.
fn becomes_a_legendary_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = g.obj(item.object).attached_to else {
        return Ok(());
    };
    instruction(g, |g| {
        lands::enchanted_land_becomes_creature_until_end_of_turn(
            g,
            item,
            (8, 12),
            None,
            Subtype::Spirit,
            Keywords::of(&[Keyword::Trample]),
            None,
        );
        g.add_effect(item.object, land, EffectKind::AddSupertypes(LEGENDARY), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[
        ability(
            cost("{2}"),
            becomes_a_legendary_spirit,
            "{2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample until end of turn. It's still a land.",
        ),
        triggered(
            triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
            effects::may_return_this_card_from_graveyard_to_hand,
            "When enchanted land is put into a graveyard, you may return Genju of the Realm from your graveyard to your hand.",
        ),
    ],
    ..oracle::GENJU_OF_THE_REALM
};
