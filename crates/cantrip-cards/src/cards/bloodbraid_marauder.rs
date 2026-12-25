use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "This spell has cascade as long as there are four or more card types among cards in your graveyard" (CR 113.6, 207.2c): only
/// this card, and only as a spell on the stack.
fn cascade_with_delirium(view: &dyn LayerQuery, this: ObjectId, chars: &mut Chars) {
    if view.state().obj(this).zone.is(ZoneKind::Stack) && statics::delirium(view, this) {
        statics::grant_delayed_ability(view, this, chars);
    }
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        cascade_with_delirium,
        "Delirium \u{2014} This spell has cascade as long as there are four or more card types among cards in your graveyard.",
    )
    .own()],
    ..oracle::BLOODBRAID_MARAUDER
};
