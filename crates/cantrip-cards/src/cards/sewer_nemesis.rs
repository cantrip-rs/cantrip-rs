use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "As this creature enters, choose a player." (CR 614.12a)
fn choose_a_player(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::a_player_as_enters(g, entering, "Its power, toughness and mill trigger")
}

/// "Sewer Nemesis's power and toughness are each equal to the number of cards in the chosen player's graveyard." (CR 604.3,
/// 613.4a): characteristic-defining, so it applies in every zone; where no player has been chosen it is 0.
fn cards_in_the_chosen_players_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let cards = q.state().chosen_player(q.linked_to(source)).map_or(0, |player| q.state().graveyard_cards(player).count()) as i32;
    chars.power = Some(cards);
    chars.toughness = Some(cards);
}

/// "Whenever the chosen player casts a spell" (CR 601.2i, 607.2d).
fn the_chosen_player_casts_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if q.state().chosen_player(q.linked_to(me)) == Some(*player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

fn that_player_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_player),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        cards_in_the_chosen_players_graveyard,
        "Sewer Nemesis's power and toughness are each equal to the number of cards in the chosen player's graveyard.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, the_chosen_player_casts_a_spell),
        that_player_mills_a_card,
        "Whenever the chosen player casts a spell, that player mills a card.",
    )],
    ..oracle::SEWER_NEMESIS
};
