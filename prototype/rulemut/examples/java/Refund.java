public class Refund {
    public static int refund(int captured, int prior, int requested) {
        int remaining = captured - prior;
        if (requested > remaining) throw new IllegalArgumentException("limit");
        return requested;
    }
}
