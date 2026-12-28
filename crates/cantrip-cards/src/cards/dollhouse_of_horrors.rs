use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{copy, lands, statics};
use cantrip_oracle as oracle;

/// "This token gets +1/+1 for each Construct you control" (CR 613.4c): the token itself among them while it is one, the type read
/// through the words of the text that gave the token this ability, then the token's own (CR 612.1-2, `exception_words`): from a Dollhouse
/// whose "Construct" was changed to "Bear" the token counts Bears.
fn plus_one_for_each_construct_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let construct = exception_words(q, source, &EXCEPTION).subtype(Subtype::Construct);
    let constructs = lands::count_you_control(q, source, &|c| c.has_subtype(construct));
    chars.power = chars.power.map(|v| v + constructs);
    chars.toughness = chars.toughness.map(|v| v + constructs);
}

/// The ability the token has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for it to be referred to by. A
/// copy of the token has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Dollhouse of Horrors (copy exception)",
    text: "This token gets +1/+1 for each Construct you control.",
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_for_each_construct_you_control,
        "This token gets +1/+1 for each Construct you control.",
    )],
    ..CardDef::BLANK
};

/// "Create a token that's a copy of the exiled card, except it's a 0/0 Construct artifact in addition to its other types and it has [the
/// exception's ability]. It gains haste until end of turn." (CR 707.9a-b, 611.2a): the haste is no part of the copiable values.
fn build_a_doll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = g.history().ability_cost_objects(item.serial, CostPart(1)).next() else { return Ok(()) };
    let words = g.words(item.object);
    let construct = words.subtype(Subtype::Construct);
    let values =
        g.copiable_values(card).sized(0, 0).with_subtype(construct).with_type(CardType::Artifact).with_text_in(g.card_id(&EXCEPTION), words);
    copy::create_token_copy_with_haste(g, item, values, Duration::EndOfTurn)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(exile_from_graveyard_of(1, filters::creature)),
        build_a_doll,
        "{1}, {T}, Exile a creature card from your graveyard: Create a token that's a copy of the exiled card, except it's a 0/0 Construct artifact in addition to its other types and it has \"This token gets +1/+1 for each Construct you control.\" It gains haste until end of turn. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::DOLLHOUSE_OF_HORRORS
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
