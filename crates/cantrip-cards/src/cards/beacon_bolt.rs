use cantrip_api::*;
use cantrip_mechanics::{damage_target, jump_start, library, targets};
use cantrip_oracle as oracle;

/// "Beacon Bolt deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in
/// your graveyard." Counted as it resolves (CR 608.2h), Beacon Bolt itself still on the stack; an exiled card face down has no
/// type to count (CR 406.3a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = [Zone::exile(item.controller), Zone::graveyard(item.controller)]
        .into_iter()
        .flat_map(|zone| g.state().zone(zone).iter())
        .filter(|&&card| g.obj(card).is_card() && library::instant_or_sorcery_card(g, card))
        .count();
    damage_target(g, item, 0, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::BEACON_BOLT
};
