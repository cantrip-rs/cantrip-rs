use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, top_of_library};
use cantrip_oracle as oracle;

/// The 2/2 colorless Spirit creature token the +1 makes (CR 111.1, 105.2c): no other printed card makes it.
pub static SPIRIT: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Spirit)
};

/// "Colorless spells you cast cost {2} less to cast." (CR 601.2f, 118.7a, 105.2c): only its controller's spells, judged on the
/// spell's colors as it is cast (CR 202.2, a devoid or color-changed spell as it is), and generic mana only - never a colored or a
/// {C} symbol. The mana value is unchanged (CR 202.3).
fn colorless_spells_cost_2_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.chars(spell).colors.is_empty() { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "+1: Exile the top card of your library face down and look at it. Create a 2/2 colorless Spirit creature token. When that
/// token leaves the battlefield, put the exiled card into your hand." (CR 406.3, 111.1, 603.7): the card is hidden from every
/// other player, and this ability's controller may look at it until it leaves exile (the ruling: not a player who gains control
/// of the token). The delayed ability watches the tokens made (two under Doubling Season: the first to leave triggers it, the
/// rulings, CR 603.7b) and carries this activation's own card beside them, so each Spirit returns its own card; the card is
/// never on the battlefield, so it is never what triggers it. An empty library exiles nothing and the token is still made.
fn exile_face_down_and_make_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    let exiled: Vec<ObjectId> = g.exile_face_down(&top, None).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.look_at(item.controller, &exiled);
    g.end_sentence();
    let mut about = tokens::create(g, item.controller, &SPIRIT, 1)?;
    g.end_sentence();
    about.extend(exiled);
    g.delayed_trigger_about(DelayedWhen::AnyOfObjectsLeaves, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &about);
    Ok(())
}

/// "When that token leaves the battlefield, put the exiled card into your hand." (CR 603.7c, 400.7): the card exiled by the
/// same activation, if it is still that card in exile - its owner, the player who activated, is "you". Whether the source
/// planeswalker is still there does not matter (the ruling).
fn put_the_exiled_card_into_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card: Vec<ObjectId> =
        g.event_objects(item).iter().copied().filter(|&id| is_live(g, id) && g.obj(id).zone.is(ZoneKind::Exile)).collect();
    g.return_to_hand(&card);
    Ok(())
}

/// "Target permanent that's one or more colors" (CR 115.1, 105.2): a permanent whose colors, through the layers, are not none -
/// checked as it is chosen and again as the ability resolves (CR 608.2b). A land is normally colorless (the ruling).
fn colored_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if cantrip_mechanics::targets::permanent(q, id) && !q.chars(id).colors.is_empty())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            exile_face_down_and_make_a_spirit,
            "+1: Exile the top card of your library face down and look at it. Create a 2/2 colorless Spirit creature token. When that token leaves the battlefield, put the exiled card into your hand.",
        ),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target permanent that's one or more colors.")
            .targets(&[target(colored_permanent)]),
    ],
    delayed: &[delayed_trigger(put_the_exiled_card_into_your_hand, "When that token leaves the battlefield, put the exiled card into your hand.")],
    cost_changes: &[colorless_spells_cost_2_less],
    ..oracle::UGIN_THE_INEFFABLE
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT];
