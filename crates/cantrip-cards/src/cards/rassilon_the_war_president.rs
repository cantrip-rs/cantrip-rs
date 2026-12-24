use cantrip_api::*;
use cantrip_mechanics::{conspire, library, statics, triggers};
use cantrip_oracle as oracle;

/// "You lose 2 life and exile the top card of your library. You may play that card for as long as it remains exiled" (CR 119.3,
/// 406.3, 611.2b, 305.2a): a land as a land play too, whatever becomes of Rassilon.
fn lose_two_exile_top_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.lose_life(you, 2);
    library::exile_top_may_play(g, you, 1, you, PlayGrant { lands: true, expiry: Expiry::Never, ..PlayGrant::CAST });
    Ok(())
}

/// "Each noncreature spell you cast from exile" (CR 601.2a, 601.2i), whatever let you cast it from there.
fn noncreature_spell_you_cast_from_exile(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    !chars.is(CardType::Creature)
        && view.state().obj(affected).cast_from == Some(ZoneKind::Exile)
        && statics::spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        lose_two_exile_top_may_play,
        "At the beginning of your upkeep, you lose 2 life and exile the top card of your library. You may play that card for as long as it remains exiled.",
    )],
    delayed: &[conspire::trigger("Conspire (As you cast that spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose new targets for the copy.)")],
    statics: &[static_ability(
        Layer::Ability,
        noncreature_spell_you_cast_from_exile,
        statics::grant_delayed_ability,
        "Each noncreature spell you cast from exile has conspire.",
    )
    .everywhere()],
    ..oracle::RASSILON_THE_WAR_PRESIDENT
};
