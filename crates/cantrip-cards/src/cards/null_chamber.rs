use cantrip_api::*;
use cantrip_mechanics::{choose, library::object_has_name};
use cantrip_oracle as oracle;

/// "As this enchantment enters, you and an opponent each choose a card name other than a basic land card name." (CR 614.12a,
/// 607.2d): its controller picks the opponent, without targeting, and the two then name in turn order from the active player
/// (CR 101.4). Neither name is one player's afterwards: both stop everyone.
fn two_players_name_a_card(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let (you, this) = (entering.controller, entering.object);
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let opponent = choose::player(g, you, this, opponents, "chooses a card name", 0)?;
    let choosers: Vec<PlayerId> = g.state().apnap().filter(|&p| p == you || Some(p) == opponent).collect();
    let mut names = Vec::new();
    for chooser in choosers {
        let ask = RequestKind::ChooseName { source: this, looked_at: Vec::new(), suggestion: None, kind: NameKind::OTHER_THAN_BASIC_LAND };
        if let Answer::Name(name) = g.ask(chooser, ask)? {
            names.extend(name);
        }
    }
    entering.chosen_card = names.first().copied();
    entering.other_chosen_card = names.get(1).copied();
    Ok(())
}

/// "The chosen names" (CR 607.2d): the first and the other, each kept in its own place.
fn chosen_names(q: &dyn Query, asker: &Asker) -> Vec<CardId> {
    let this = q.linked_to(asker);
    q.state().chosen_card(this).into_iter().chain(q.state().chosen_cards(this)).collect()
}

/// "Spells with the chosen names can't be cast" (CR 101.2, 201.4, 601.3): any player's spell, judged by its name as it would be cast.
fn not_spells_with_a_chosen_name(q: &dyn Query, asker: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !chosen_names(q, asker).into_iter().any(|name| object_has_name(q, spell, name))
}

/// "... and lands with the chosen names can't be played" (CR 101.2, 305.1): any player, the land judged by the face it would be
/// played as.
fn not_lands_with_a_chosen_name(q: &dyn Query, asker: &Asker, _: PlayerId, _: ObjectId, face: CardId) -> bool {
    !chosen_names(q, asker).into_iter().any(|name| q.card(name).name == q.card(face).name)
}

pub static CARD: CardDef = CardDef {
    enters: Some(two_players_name_a_card),
    spell_rules: &[not_spells_with_a_chosen_name],
    land_play_rules: &[not_lands_with_a_chosen_name],
    ..oracle::NULL_CHAMBER
};
