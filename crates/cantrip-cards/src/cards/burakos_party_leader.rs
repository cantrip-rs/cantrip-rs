use cantrip_api::*;
use cantrip_mechanics::{lands, party, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Burakos is also a Cleric, Rogue, Warrior, and Wizard" (CR 604.3, 613.1d): a characteristic-defining ability, so it is all of them in
/// every zone, and stays an Orc.
fn also_a_cleric_rogue_warrior_and_wizard(view: &dyn LayerQuery, me: ObjectId, chars: &mut Chars) {
    statics::also_a::<{ lands::sub(Subtype::Cleric) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Rogue) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Warrior) }>(view, me, chars);
    statics::also_a::<{ lands::sub(Subtype::Wizard) }>(view, me, chars);
}

/// "Defending player loses X life and you create X Treasure tokens, where X is the number of creatures in your party" (CR 508.5,
/// 700.8a): X is counted once, as the ability resolves.
fn drain_and_create_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller);
    if let Some(defending) = g.defending_player(item.object) {
        g.lose_life(defending, x as i32);
    }
    tokens::create(g, item.controller, &tokens::TREASURE, x)?;
    Ok(())
}

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul
// Zealot.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        drain_and_create_treasures,
        "Whenever Burakos attacks, defending player loses X life and you create X Treasure tokens, where X is the number of creatures in your party.",
    )],
    statics: &[characteristic_defining(Layer::Type, also_a_cleric_rogue_warrior_and_wizard, "Burakos is also a Cleric, Rogue, Warrior, and Wizard.")],
    ..oracle::BURAKOS_PARTY_LEADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
