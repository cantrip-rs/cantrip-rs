use cantrip_api::*;
use cantrip_mechanics::{history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "As long as Ratonhnhaké:ton hasn't dealt damage yet" (CR 604.1, 611.3a): only itself, while it has dealt none since it
/// became this object.
fn itself_while_it_has_dealt_no_damage(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && !history::has_dealt_damage(view.history(), source)
}

/// "It has hexproof and can't be blocked" (CR 702.11, 613.1f).
fn hexproof_and_unblockable(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Hexproof).with(Keyword::CantBeBlocked);
}

/// "Target Equipment card from your graveyard" (CR 115.1, 205.3g), Equipment read through this card's words (CR 612).
fn equipment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Equipment])
}

/// "Return target Equipment card from your graveyard to the battlefield, then attach it to that token." (CR 603.12, 701.3b):
/// the Equipment is on the battlefield before it is attached; with the token gone, or one it can't equip, it stays unattached.
fn return_the_equipment_and_attach_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let equipment = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if let Some(token) = item.subject.object() {
        g.attach(equipment, token);
    }
    Ok(())
}

/// "Create a 1/1 black Assassin creature token with menace. When you do, ..." (CR 603.12).
fn create_an_assassin_and_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_and_when_you_do(g, item, &tokens::ASSASSIN_1_1_BLACK_MENACE, 1)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_it_has_dealt_no_damage,
        hexproof_and_unblockable,
        "As long as Ratonhnhaké:ton hasn't dealt damage yet, it has hexproof and can't be blocked.",
    )],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        create_an_assassin_and_when_you_do,
        "Whenever Ratonhnhaké:ton deals combat damage to a player, create a 1/1 black Assassin creature token with menace. When you do, return target Equipment card from your graveyard to the battlefield, then attach it to that token.",
    )],
    delayed: &[delayed_trigger(
        return_the_equipment_and_attach_it,
        "When you do, return target Equipment card from your graveyard to the battlefield, then attach it to that token.",
    )
    .targets(&[target(equipment_card_in_your_graveyard)])],
    ..oracle::RATONHNHAK_TON
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASSASSIN_1_1_BLACK_MENACE];
