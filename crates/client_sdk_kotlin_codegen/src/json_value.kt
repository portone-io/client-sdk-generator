import android.os.Parcelable
import kotlinx.parcelize.Parcelize
import org.json.JSONObject

@Parcelize
sealed class JsonValue : Parcelable {
    object Null : JsonValue()
    data class Bool(val value: Boolean) : JsonValue()
    data class Integer(val value: Long) : JsonValue()
    data class Decimal(val value: Double) : JsonValue()
    data class Text(val value: String) : JsonValue()
    data class Array(val value: List<JsonValue>) : JsonValue()
    data class Object(val value: Map<String, JsonValue>) : JsonValue()

    fun toJson(): Any = when (this) {
        Null -> JSONObject.NULL
        is Bool -> value
        is Integer -> value
        is Decimal -> value
        is Text -> value
        is Array -> value.map { it.toJson() }
        is Object -> value.mapValues { it.value.toJson() }
    }
}
