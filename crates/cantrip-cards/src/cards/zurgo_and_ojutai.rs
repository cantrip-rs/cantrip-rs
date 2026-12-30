use cantrip_api::*;
use cantrip_mechanics::{choose, history, library, select, statics};
use cantrip_oracle as oracle;

/// "Whenever one or more Dragons you control deal combat damage to a player or battle" (CR 510.2, 603.2c, 310.6): each Dragon
/// that dealt some is a member of the batch for the player or battle it damaged (`data[1]`, `batch_by_data`), so it triggers once
/// for each of them. "Dragon" is a word of its text (CR 612).
fn dragons_deal_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target, amount, kind, .. } = *event else { return None };
    if !kind.is_combat() || amount == 0 || q.controller(source) != me.controller || !q.chars(source).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) {
        return None;
    }
    let damaged = match target {
        Target::Player(player) => player.0 as u32,
        Target::Object(battle) if q.chars(battle).is(CardType::Battle) => u32::MAX - battle.0,
        _ => return None,
    };
    Some(Fired { subject: Target::Object(source), data: [0, damaged] })
}

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any
/// order. You may return one of those Dragons to its owner's hand." (CR 401.4, 608.2c-d): one of the Dragons that dealt the
/// damage, chosen as this resolves and not targeted (the ruling), if it is still on the battlefield.
fn look_then_return_one_of_those_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::look_at_top(g, you, item.object, 3, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    g.end_sentence();
    let mut dragons: Vec<ObjectId> = Vec::new();
    for &dragon in g.event_objects(item) {
        if g.is_on_battlefield(dragon) && !dragons.contains(&dragon) {
            dragons.push(dragon);
        }
    }
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, dragons, select::cards(select::up_to(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Zurgo and Ojutai has hexproof as long as it entered this turn." (CR 702.11b, 400.7)
    statics: &[static_ability(
        Layer::Ability,
        history::itself_while_it_entered_this_turn,
        statics::have_hexproof,
        "Zurgo and Ojutai has hexproof as long as it entered this turn.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, dragons_deal_combat_damage),
        look_then_return_one_of_those_dragons,
        "Whenever one or more Dragons you control deal combat damage to a player or battle, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. You may return one of those Dragons to its owner's hand.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::ZURGO_AND_OJUTAI
};
