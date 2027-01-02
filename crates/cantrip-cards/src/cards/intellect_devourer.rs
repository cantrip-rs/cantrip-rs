use cantrip_api::*;
use cantrip_mechanics::{each_opponent_chooses_a_card_in_hand_to_exile, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Devour Intellect - ... each opponent exiles a card from their hand until this creature leaves the battlefield" (CR 101.4,
/// 610.3): all choose, then all the cards are exiled together, returning to their owners' hands. A Devourer that has left
/// the battlefield exiles nothing (CR 610.3b, the ruling).
fn devour_intellect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !is_live(g, item.object) {
        return Ok(());
    }
    let cards = each_opponent_chooses_a_card_in_hand_to_exile(g, item.controller, item.object)?;
    g.exile_with(&cards, g.linked(item), true);
    Ok(())
}

/// "Body Thief - You may play lands and cast spells from among cards exiled with this creature" (CR 607.2a, 601.3): its
/// controller, any card exiled by this object's Devour Intellect.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        devour_intellect,
        "Devour Intellect \u{2014} When this creature enters, each opponent exiles a card from their hand until this creature leaves the battlefield.",
    )],
    // "If you cast a spell this way, you may spend mana as though it were mana of any color to cast it" (CR 609.4b).
    exile_casts: &[ExileCast {
        text: "Body Thief \u{2014} You may play lands and cast spells from among cards exiled with this creature. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: true,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::INTELLECT_DEVOURER
};
