use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target spell, then roll a d20 and add that spell's mana value. 1—14 | You may cast the exiled card for as long as it remains
/// exiled, and you may spend mana as though it were mana of any color to cast that spell. 15+ | You may cast the exiled card without
/// paying its mana cost for as long as it remains exiled." (CR 706.2, 202.3e, 609.4b, 118.9): the mana value is the spell's as it was
/// on the stack, its X counted; a spell that can't be countered is exiled all the same, and a copy of a spell leaves no card to cast.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(spell) as i32;
    g.remove_spell(spell, CounterTo::Exile);
    let grant = match g.roll_die_modified(item.controller, 20, mana_value).result {
        1..=14 => PlayGrant { any_color: true, expiry: Expiry::Never, ..PlayGrant::CAST },
        15.. => PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::Never, ..PlayGrant::CAST },
        _ => return Ok(()),
    };
    if let Some(card) = g.found_after_move(spell)
        && g.obj(card).zone.is(ZoneKind::Exile)
    {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::GALES_REDIRECTION };
