use crate::work::store::incoming_message::IncomingMessage;

/// The messages of each place together, since each place gets an answer of its own. The place the owner
/// wrote in last comes last.
pub fn group_by_place(messages: Vec<IncomingMessage>) -> Vec<Vec<IncomingMessage>> {
    let mut groups: Vec<Vec<IncomingMessage>> = Vec::new();
    for message in messages {
        match groups.iter_mut().find(|group| group[0].place == message.place) {
            Some(group) => group.push(message),
            None => groups.push(vec![message]),
        }
    }
    groups.sort_by_key(|group| group.last().map(|message| message.id));

    groups
}

#[cfg(test)]
mod tests {
    use super::group_by_place;
    use crate::work::owner::owner_place::OwnerPlace;
    use crate::work::store::incoming_message::IncomingMessage;

    #[test]
    fn keeps_what_was_written_in_one_place_together() {
        let shop = || OwnerPlace::Project("shop".to_owned());
        let messages = [(1, shop()), (2, OwnerPlace::General), (3, shop())].map(|(id, place)| IncomingMessage {
            id,
            place,
            source_id: id.to_string(),
            text: String::new(),
            image_ids: Vec::new(),
        });

        let ids: Vec<Vec<i64>> = group_by_place(messages.to_vec())
            .iter()
            .map(|group| group.iter().map(|message| message.id).collect())
            .collect();

        assert_eq!(ids, [vec![2], vec![1, 3]]);
    }
}
