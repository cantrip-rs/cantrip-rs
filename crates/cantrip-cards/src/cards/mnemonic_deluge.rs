use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from a graveyard. Copy that card three times. You may cast the copies without paying their
/// mana costs. Exile Mnemonic Deluge." The target is exiled (a new object, CR 400.7) and the copies are made of that card in exile (CR
/// 707.12); each is cast while this resolves, whatever its timing (CR 608.2g), in any order, and one not cast ceases to exist (CR
/// 707.10a). With the target gone this spell does nothing at all, and goes to the graveyard (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        let exiled = g.exile(card);
        g.end_sentence();
        let copies: Vec<ObjectId> = (0..3).filter_map(|_| g.create_copy_in_exile(exiled, item.controller)).collect();
        g.end_sentence();
        choose::cast_any_number_free(g, item.controller, item.object, &copies)?;
    }
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_A_GRAVEYARD], effect),
    ..oracle::MNEMONIC_DELUGE
};
