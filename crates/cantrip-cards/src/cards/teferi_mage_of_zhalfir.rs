use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creature cards you own that aren't on the battlefield" (CR 611.3a, 108.3): in a hand, library, graveyard, exile or the
/// command zone, and a creature spell on the stack, which is a card there (CR 108.2, 112.1); a token or a copy is no card.
fn creature_cards_you_own_off_the_battlefield(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let o = q.state().obj(affected);
    so_far.is(CardType::Creature) && o.zone.kind() != ZoneKind::Battlefield && o.owner == q.controller(source) && !o.token && !o.card_copy
}

fn have_flash(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flash);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        creature_cards_you_own_off_the_battlefield,
        have_flash,
        "Creature cards you own that aren't on the battlefield have flash.",
    )
    .everywhere()],
    cast_rules: &[statics::opponents_cast_spells_only_as_sorceries],
    ..oracle::TEFERI_MAGE_OF_ZHALFIR
};
