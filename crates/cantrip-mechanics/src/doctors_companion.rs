//! Doctor's companion (CR 702.124m): "You can have two commanders if the other is the Doctor." It modifies the rules for deck
//! construction in the Commander variant and functions before the game begins (CR 702.124a), so there is nothing for the engine to do with
//! it in a game: a deck is checked where every partner ability is, in `DeckRules` of `Cantrip.Protocol`. A card in the game still has it,
//! though, and Rose Noble asks of a spell whether it does.

use cantrip_api::*;

/// Whether a rules text has a line that is doctor's companion, its reminder text or not.
fn printed_in(text: &str) -> bool {
    text.lines().any(|line| line.split('(').next().is_some_and(|line| line.trim() == "Doctor's companion"))
}

/// Whether an object has doctor's companion (CR 702.124m): the card whose characteristics it has now prints it, so a copy of such a
/// card has it and an object that is face down does not (CR 707.2, 708.2a). Rose Noble asks it of a spell.
pub fn has_doctors_companion(q: &dyn Query, id: ObjectId) -> bool {
    printed_in(q.card(q.chars(id).card).text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doctors_companion_is_a_line_of_its_own_with_or_without_its_reminder() {
        assert!(printed_in("Doctor's companion (You can have two commanders if the other is the Doctor.)"));
        assert!(printed_in("Trample\nDoctor's companion"));
        assert!(!printed_in("Partner (You can have two commanders if both have partner.)"));
        assert!(!printed_in("Whenever you cast a Doctor spell or creature spell with doctor's companion, draw a card."));
        assert!(!printed_in(""));
    }
}
