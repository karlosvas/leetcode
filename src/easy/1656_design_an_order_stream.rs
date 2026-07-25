// 1656. Design an Ordered Stream
// Solved
// Easy

struct OrderedStream {
    stream_vec: Vec<Option<String>>,
    pointer_l: usize,
    pointer_r: usize,
}

impl OrderedStream {
    fn new(n: i32) -> Self {
        Self {
            stream_vec: vec![None; n as usize],
            pointer_l: 0,
            pointer_r: 0,
        }
    }

    fn insert(&mut self, id_key: i32, value: String) -> Vec<String> {
        self.stream_vec[(id_key - 1) as usize] = Some(value);

        while let Some(s) = self.stream_vec.get(self.pointer_r)
            && s.is_some()
        {
            self.pointer_r += 1;
        }

        let aux: Vec<String> = self.stream_vec[self.pointer_l..self.pointer_r]
            .iter()
            .flatten()
            .cloned()
            .collect();

        self.pointer_l = self.pointer_r;

        aux
    }
}

// There is a stream of n (idKey, value) pairs arriving in an arbitrary order, where idKey is an integer between 1 and n and value is a string. No two pairs have the same id.
//
// Design a stream that returns the values in increasing order of their IDs by returning a chunk (list) of values after each insertion. The concatenation of all the chunks should result in a list of the sorted values.
//
// Implement the OrderedStream class:
//
//     OrderedStream(int n) Constructs the stream to take n values.
//     String[] insert(int idKey, String value) Inserts the pair (idKey, value) into the stream, then returns the largest possible chunk of currently inserted values that appear next in the order.
