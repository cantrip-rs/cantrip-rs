use cantrip_api::*;
use cantrip_mechanics::{lands, library, select, statics};
use cantrip_oracle as oracle;

/// "A Desert card" (CR 205.3i): a card with the subtype Desert.
const DESERT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Desert)]).called("Desert");

/// "Search your library for a Desert card, put it onto the battlefield tapped, then shuffle" (CR 701.23, 205.3i).
fn search_for_a_desert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, DESERT_CARD, true)?;
    Ok(())
}

/// "Colossal Rattlewurm has flash as long as you control a Desert" (CR 113.6, 113.6e, 702.8a): flash it has itself, on the
/// stack and on the battlefield, which what asks for "flash" sees.
fn flash_with_a_desert(q: &dyn LayerQuery, this: ObjectId, chars: &mut Chars) {
    if matches!(q.state().obj(this).zone.kind(), ZoneKind::Stack | ZoneKind::Battlefield)
        && statics::itself_while_you_control_a::<{ lands::sub(Subtype::Desert) }>(q, this, this, chars)
    {
        chars.keywords = chars.keywords.with(Keyword::Flash);
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself, flash_with_a_desert, "Colossal Rattlewurm has flash as long as you control a Desert.").own()],
    // Whether it can be cast now is asked once, as the casting begins (the ruling). Trample is a core keyword.
    flash_if: Some(statics::you_control_a::<{ lands::sub(Subtype::Desert) }>),
    abilities: &[ability(
        cost("{1}{G}").and(EXILE_THIS),
        search_for_a_desert,
        "{1}{G}, Exile this card from your graveyard: Search your library for a Desert card, put it onto the battlefield tapped, then shuffle.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::COLOSSAL_RATTLEWURM
};
